// Copyright 2025 RISC Zero, Inc.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::rc::Rc;

use risc0_binfmt::{MemoryImage, Program};
use risc0_circuit_rv32im_sys::RawPreflightCycle;
use risc0_zkp::field::Elem;
use test_log::test;

use crate::{
    execute::{
        platform::{major, CycleState},
        testutil::{self, NullSyscall, DEFAULT_SESSION_LIMIT},
        DEFAULT_SEGMENT_LIMIT_PO2,
    },
    prove::{hal::StepMode, segment_prover, witgen::WitnessGenerator, PreflightResults},
    zirgen::circuit::{ExtVal, LAYOUT_GLOBAL, REGCOUNT_DATA},
    MAX_INSN_CYCLES,
};

fn run_preflight(program: Program) {
    let image = MemoryImage::new_kernel(program);
    let result = testutil::execute(
        image,
        DEFAULT_SEGMENT_LIMIT_PO2,
        MAX_INSN_CYCLES,
        DEFAULT_SESSION_LIMIT,
        &NullSyscall,
        None,
    )
    .unwrap();
    let segments = result.segments;
    let segment = segments.first().unwrap();

    let mut rng = rand::rng();
    let rand_z = ExtVal::random(&mut rng);

    segment.preflight(rand_z).unwrap();
}

#[test]
fn basic() {
    run_preflight(testutil::kernel::basic());
}

#[test]
fn simple_loop() {
    run_preflight(testutil::kernel::simple_loop(500000));
}

fn fwd_rev_ab_test(program: Program) {
    let image = MemoryImage::new_kernel(program);

    let session = testutil::execute(
        image,
        DEFAULT_SEGMENT_LIMIT_PO2,
        MAX_INSN_CYCLES,
        testutil::DEFAULT_SESSION_LIMIT,
        &testutil::NullSyscall,
        None,
    )
    .unwrap();

    cfg_if::cfg_if! {
        if #[cfg(feature = "cuda")] {
            use risc0_zkp::hal::cuda::CudaHalPoseidon2;
            use crate::prove::hal::cuda::CudaCircuitHalPoseidon2;
            let hal = Rc::new(CudaHalPoseidon2::new());
            let circuit_hal = CudaCircuitHalPoseidon2::new(hal.clone());
        // } else if #[cfg(any(all(target_os = "macos", target_arch = "aarch64"), target_os = "ios"))] {
        //     use risc0_zkp::hal::metal::MetalHalSha256;
        //     use crate::prove::hal::metal::MetalCircuitHal;
        //     let hal = Rc::new(MetalHalSha256::new());
        //     let circuit_hal = MetalCircuitHal::new(hal.clone());
        } else {
            let suite = risc0_zkp::core::hash::poseidon2::Poseidon2HashSuite::new_suite();
            let hal = Rc::new(risc0_zkp::hal::cpu::CpuHal::new(suite));
            let circuit_hal = crate::prove::hal::cpu::CpuCircuitHal;
        }
    }

    let mut rng = rand::rng();
    let rand_z = ExtVal::random(&mut rng);

    let segments = session.segments;
    for segment in segments {
        tracing::debug!("fwd");

        let preflight_results = PreflightResults::new(&segment, rand_z).unwrap();

        let fwd_witgen = WitnessGenerator::new(
            hal.as_ref(),
            &circuit_hal,
            preflight_results.clone(),
            StepMode::SeqForward,
        )
        .unwrap();
        tracing::debug!("rev");
        let rev_witgen = WitnessGenerator::new(
            hal.as_ref(),
            &circuit_hal,
            preflight_results.clone(),
            StepMode::SeqReverse,
        )
        .unwrap();
        let cycles = 1 << segment.po2;
        let fwd_vec = fwd_witgen.data.to_vec();
        let rev_vec = rev_witgen.data.to_vec();
        for row in 0..cycles {
            let fwd_row = &fwd_vec[row * REGCOUNT_DATA..row * REGCOUNT_DATA + REGCOUNT_DATA];
            let rev_row = &rev_vec[row * REGCOUNT_DATA..row * REGCOUNT_DATA + REGCOUNT_DATA];
            assert_eq!(fwd_row, rev_row, "cycle: {row}");
        }
    }
}

#[test]
fn fwd_rev_ab_basic() {
    fwd_rev_ab_test(testutil::kernel::basic());
}

#[test]
fn fwd_rev_ab_split() {
    fwd_rev_ab_test(testutil::kernel::simple_loop(2000));
}

/// The `totalCycles` global must equal the number of rows in the trace: the circuit requires the
/// row preceding each first-cycle row (circularly) to have cycle number `totalCycles - 1`. A
/// prover that claims a different trace length (e.g. half of it, as if the trace held two
/// executions) must fail witness generation.
///
/// The tampered cases use the sequential step modes: the parallel mode does not unwind cleanly
/// on a constraint failure (worker threads keep running while the error propagates).
#[test]
fn total_cycles_mismatch_fails() {
    let image = MemoryImage::new_kernel(testutil::kernel::basic());
    let result = testutil::execute(
        image,
        DEFAULT_SEGMENT_LIMIT_PO2,
        MAX_INSN_CYCLES,
        DEFAULT_SESSION_LIMIT,
        &NullSyscall,
        None,
    )
    .unwrap();
    let segment = result.segments.first().unwrap();
    let prover = segment_prover().unwrap();
    let offset = LAYOUT_GLOBAL.total_cycles._super.offset;
    let total_cycles = 1u32 << segment.po2;

    // Sanity check: the honest value proves and verifies.
    let results = prover.preflight(segment).unwrap();
    assert_eq!(results.global[offset], total_cycles.into());
    let seal = prover.prove_core(results).unwrap();
    crate::verify(&seal).unwrap();

    let suite = risc0_zkp::core::hash::poseidon2::Poseidon2HashSuite::new_suite();
    let hal = risc0_zkp::hal::cpu::CpuHal::new(suite);
    let circuit_hal = crate::prove::hal::cpu::CpuCircuitHal;
    let mut rng = rand::rng();
    let rand_z = ExtVal::random(&mut rng);

    // Claiming a shorter trace (two executions of half the length) or a longer one must fail.
    for (claimed, mode) in [
        (total_cycles / 2, StepMode::SeqForward),
        (total_cycles / 2, StepMode::SeqReverse),
        (total_cycles * 2, StepMode::SeqForward),
    ] {
        let mut results = PreflightResults::new(segment, rand_z).unwrap();
        results.global[offset] = claimed.into();
        match WitnessGenerator::new(&hal, &circuit_hal, results, mode) {
            Ok(_) => panic!("witgen accepted totalCycles = {claimed} ({mode:?})"),
            Err(err) => tracing::debug!("expected failure ({claimed}, {mode:?}): {err:#}"),
        }
    }
}

/// Each paging mode accepts only its own range of indexes into the merkle tree of memory: nodes
/// are `[1, 2^22)`, pages (the leaves) are `[2^22, 2^23)`, and the two "done" cycles are pinned to
/// `2^23` (load) and `0` (store). An index outside the range for its mode aliases memory which
/// belongs to another index, letting a word be paged out twice, which breaks the memory argument.
///
/// Every tampered index below still satisfies the ordering check against the previous index
/// (increasing on load, decreasing on store), so the range check is what must reject it, and it
/// must do so on the paging cycle itself rather than on a later cycle.
#[test]
fn paging_idx_out_of_range_fails() {
    const NODES: u32 = 1 << 22;
    const PAGING_MINOR: u8 = (CycleState::PoseidonPaging as u32 % 8) as u8;

    let image = MemoryImage::new_kernel(testutil::kernel::basic());
    let result = testutil::execute(
        image,
        DEFAULT_SEGMENT_LIMIT_PO2,
        MAX_INSN_CYCLES,
        DEFAULT_SESSION_LIMIT,
        &NullSyscall,
        None,
    )
    .unwrap();
    let segment = result.segments.first().unwrap();

    let suite = risc0_zkp::core::hash::poseidon2::Poseidon2HashSuite::new_suite();
    let hal = risc0_zkp::hal::cpu::CpuHal::new(suite);
    let circuit_hal = crate::prove::hal::cpu::CpuCircuitHal;
    let mut rng = rand::rng();
    let rand_z = ExtVal::random(&mut rng);

    // Sanity check: the honest indexes are accepted, and are within the range for their mode.
    let honest = PreflightResults::new(segment, rand_z).unwrap();
    WitnessGenerator::new(&hal, &circuit_hal, honest.clone(), StepMode::SeqForward).unwrap();
    let is_paging =
        |cycle: &RawPreflightCycle| cycle.major == major::POSEIDON0 && cycle.minor == PAGING_MINOR;
    for cycle in honest.trace.cycles.iter().filter(|c| is_paging(c)) {
        let range = match cycle.machine_mode {
            0 | 4 => 1..NODES,
            1 | 3 => NODES..2 * NODES,
            2 => 2 * NODES..2 * NODES + 1,
            5 => 0..1,
            mode => panic!("unexpected paging mode {mode}"),
        };
        assert!(range.contains(&cycle.paging_idx), "{cycle:?}");
    }

    // (mode, tampered index) for the first paging cycle of each mode.
    for (mode, bad_idx) in [
        (0, NODES),         // LoadNode with the index of a page
        (1, 2 * NODES),     // LoadPage past the last page
        (2, 2 * NODES + 1), // LoadDone not at the end
        (3, NODES - 1),     // StorePage with the index of a node
        (4, 0),             // StoreNode below the root
    ] {
        let mut results = honest.clone();
        let (row, cycle) = results
            .trace
            .cycles
            .iter_mut()
            .enumerate()
            .find(|(_, cycle)| is_paging(cycle) && cycle.machine_mode == mode)
            .unwrap_or_else(|| panic!("no paging cycle with mode {mode}"));
        tracing::debug!("mode {mode}: row {row}, {} -> {bad_idx}", cycle.paging_idx);
        cycle.paging_idx = bad_idx;

        match WitnessGenerator::new(&hal, &circuit_hal, results, StepMode::SeqForward) {
            Ok(_) => panic!("witgen accepted paging index {bad_idx} in mode {mode}"),
            Err(err) => {
                // The range check is a lookup, so its failure is a table error. Without the
                // range check, the failure would instead be a memory mismatch on the next cycle.
                let msg = format!("{err:#}");
                assert!(msg.contains("u8/16 table error"), "mode {mode}: {msg}");
            }
        }
    }
}
