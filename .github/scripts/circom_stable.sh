RISC0_LIB_HASH=$(git hash-object -- groth16_proof/groth16/risc0.circom | awk '{ print $1 }')
RISC0_LIB_EXPECTED_HASH="469cdfa6fe4116bc27d1c8d126ec267a841cbd1e"
if [ $RISC0_LIB_HASH != $RISC0_LIB_EXPECTED_HASH ]; then
    echo "Unexpected hash of risc0.circom: $RISC0_LIB_HASH"
    exit 1
fi
    
STARK_VERIFY_HASH=$(git hash-object -- groth16_proof/groth16/stark_verify.circom | awk '{ print $1 }')
STARK_VERIFY_EXPECTED_HASH="c93cbd36eece82c992ecf11b05b3250c341041a5"
if [ $STARK_VERIFY_HASH != $STARK_VERIFY_EXPECTED_HASH ]; then
    echo "Unexpected hash of stark_verify.circom: $STARK_VERIFY_HASH"
    exit 1
fi
