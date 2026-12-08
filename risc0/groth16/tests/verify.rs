// Copyright 2024 RISC Zero, Inc.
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

#[cfg(test)]
mod tests {
    use risc0_groth16::{ProofJson, PublicInputsJson, Verifier, VerifyingKeyJson};

    const TEST_VERIFICATION_KEY: &str = include_str!("data/verification_key.json");
    const TEST_PROOF: &str = include_str!("data/proof.json");
    const TEST_PUBLIC_INPUTS: &str = include_str!("data/public.json");

    #[test]
    fn test_verify() {
        let verifying_key: VerifyingKeyJson = serde_json::from_str(TEST_VERIFICATION_KEY).unwrap();
        let proof: ProofJson = serde_json::from_str(TEST_PROOF).unwrap();
        let public_inputs = PublicInputsJson {
            values: serde_json::from_str(TEST_PUBLIC_INPUTS).unwrap(),
        };
        let verifier = Verifier::from_json(proof, public_inputs, verifying_key).unwrap();
        verifier.verify().unwrap();
    }

    #[test]
    fn test_reject_out_of_range_coordinates() {
        const PI_A_X: &str =
            "19752044163435112998099796779947263139365269296294968520404327719124263547111";
        // PI_A_X + 2^256 and -PI_A_X are different integers from PI_A_X, and neither fits in an
        // unsigned 256-bit value, so the proof must not be accepted with them.
        const PI_A_X_PLUS_2_256: &str =
            "135544133400751308421670781788635170992635253961935532559861911727037393187047";
        const NEG_PI_A_X: &str =
            "-19752044163435112998099796779947263139365269296294968520404327719124263547111";

        for value in [PI_A_X_PLUS_2_256, NEG_PI_A_X] {
            let verifying_key: VerifyingKeyJson =
                serde_json::from_str(TEST_VERIFICATION_KEY).unwrap();
            let proof: ProofJson =
                serde_json::from_str(&TEST_PROOF.replacen(PI_A_X, value, 1)).unwrap();
            let public_inputs = PublicInputsJson {
                values: serde_json::from_str(TEST_PUBLIC_INPUTS).unwrap(),
            };
            assert!(
                Verifier::from_json(proof, public_inputs, verifying_key).is_err(),
                "coordinate {value} was accepted"
            );
        }
    }
}
