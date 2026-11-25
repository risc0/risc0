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

use risc0_zkp::core::digest::Digest;
use risc0_zkp::digest;

/// Smallest cycle limit, as a power of two (po2), supported as a lift program.
pub const MIN_LIFT_PO2: usize = 14;

/// Control IDs allowed in the default set of recursion programs. Includes control IDs for the base
/// set of recursion programs, and each power-of-two of the rv32im circuit, using Poseidon2.
pub const ALLOWED_CONTROL_IDS: &[Digest] = &[
    digest!("a681c3606ce2056a11db411f92591859d4813317383d4f1fa166e91bc8fe5648"), // recursion identity.zkr
    digest!("be90046f2f27635c10f4b440c21cec1ab9be7c0ceedbcb771be8e62a47b6ef4a"), // recursion join.zkr
    digest!("7b3c9443ee71c5319e3a85667da1d34584bf7a5de3a71e409c87681d37f0b670"), // recursion join_povw.zkr
    digest!("38e835163b7a1d2980ba686e13021c16adffa71af7533f46edfc7a634d78c21a"), // recursion join_unwrap_povw.zkr
    digest!("ab77cf64d9f5207614aeb219bc3e3831efb5f6167d0e442496b0ca76c23a8f22"), // recursion lift_rv32im_v2_14.zkr
    digest!("d011cf68001814704b31486b3e4dca6dd3fb6733dfd6f4509254c02802a9fc08"), // recursion lift_rv32im_v2_15.zkr
    digest!("edec36426fcf091a0c099b52515e3f06da71cf3054d55f20b40fb756cd8f0023"), // recursion lift_rv32im_v2_16.zkr
    digest!("7a1d6070ad78ee1335acd163aa92e55e456b2f5f9ff3236b23865f67daba8a53"), // recursion lift_rv32im_v2_17.zkr
    digest!("a4fb1972d999bb76df9d654768fd626825abf462055f93027cbcd3047b74a949"), // recursion lift_rv32im_v2_18.zkr
    digest!("1540d155f0afe829b4c7631f1079105c7ad6474088fb83060fcae60479bb2c71"), // recursion lift_rv32im_v2_19.zkr
    digest!("5bc1805599afab164f66b843a7eaca540c65bf7126a1cc71cb1556174c089020"), // recursion lift_rv32im_v2_20.zkr
    digest!("b167f9660a5b4b22e2219f0b25e6e951c38eaa5a19a17e44a32af664a444ac13"), // recursion lift_rv32im_v2_21.zkr
    digest!("65d9ba75964b8202fe46ce5e1883f47424821f680a263f13112e822a70907013"), // recursion lift_rv32im_v2_22.zkr
    digest!("15100f6231bf8d5f27e4411e0ec2d33e4c2d772d8a2aff0e56053839eb7b8223"), // recursion lift_rv32im_v2_povw_14.zkr
    digest!("140c0047786d224e99236941cd3a073237f20e6caf16e9484981d93b79c98304"), // recursion lift_rv32im_v2_povw_15.zkr
    digest!("3a02b55090bfc9043e93bb4b386724459a0dd4355d3a802d4710302d3380d20f"), // recursion lift_rv32im_v2_povw_16.zkr
    digest!("38ce8455dca0640aa40a54257efdf114017d066e058c4943ca40eb670b3ee90c"), // recursion lift_rv32im_v2_povw_17.zkr
    digest!("d0b6d0176ce5265c9df4a33eb634b74ef0bd85326998fd676de5da5eb325be0c"), // recursion lift_rv32im_v2_povw_18.zkr
    digest!("72004d36267ad07795a6cb5972a8086f3cc33e0a472adb21c66bbf51af7f7d37"), // recursion lift_rv32im_v2_povw_19.zkr
    digest!("35a5c96f452bd64d3c4b9c565bc9ce43dce8121211b77c63a5ce793ae6a23e4d"), // recursion lift_rv32im_v2_povw_20.zkr
    digest!("6dd5783a7a45483e4e6f473234b7940f859795745e31f9745ebcff30ad5d3d6d"), // recursion lift_rv32im_v2_povw_21.zkr
    digest!("4acbae6c99967f25cd967b58d13b5a61f39b623654e810668a27a871846b370b"), // recursion lift_rv32im_v2_povw_22.zkr
    digest!("f8d1a9137a554402c2d05f3508c41642dde583520e481319042a4655695f8a51"), // recursion resolve.zkr
    digest!("bace71573d8ede518baea63d8abcc20e75e35067f01daa45b675260464f38506"), // recursion resolve_povw.zkr
    digest!("2e4c4b5553ce1f454c03734c72a5f7180361cc17b49ab426c2c3a005b8dad709"), // recursion resolve_unwrap_povw.zkr
    digest!("dd82c51235f2d871e1c95174ab99b96124fc8621d6e4666e58a4676385d1674e"), // recursion union.zkr
    digest!("42bd680f1fd01b54cd9b12030c2b393a195fbb03b06b8b09c73ed84f663f4043"), // recursion unwrap_povw.zkr
];

/// Root of the Merkle tree constructed from [ALLOWED_CONTROL_IDS], using Poseidon2.
pub const ALLOWED_CONTROL_ROOT: Digest =
    digest!("f3c18211b444616ed87c9b2507084862811e7c3b17d1b621f98c43020bb27505");

/// Control ID for the identity recursion programs (ZKR), using Poseidon over the BN254 scalar field.
pub const BN254_IDENTITY_CONTROL_ID: Digest =
    digest!("de81d091ba14062acb5023b3b36deee95624e3fd47475cb7ff64aed5f9eac20a");

/// Control IDs for included recursion programs (ZKRs), using Poseidon2 over BabyBear.
pub const POSEIDON2_CONTROL_IDS: [(&str, Digest); 32] = [
    (
        "identity.zkr",
        digest!("a681c3606ce2056a11db411f92591859d4813317383d4f1fa166e91bc8fe5648"),
    ),
    (
        "join.zkr",
        digest!("be90046f2f27635c10f4b440c21cec1ab9be7c0ceedbcb771be8e62a47b6ef4a"),
    ),
    (
        "join_povw.zkr",
        digest!("7b3c9443ee71c5319e3a85667da1d34584bf7a5de3a71e409c87681d37f0b670"),
    ),
    (
        "join_unwrap_povw.zkr",
        digest!("38e835163b7a1d2980ba686e13021c16adffa71af7533f46edfc7a634d78c21a"),
    ),
    (
        "lift_rv32im_v2_14.zkr",
        digest!("ab77cf64d9f5207614aeb219bc3e3831efb5f6167d0e442496b0ca76c23a8f22"),
    ),
    (
        "lift_rv32im_v2_15.zkr",
        digest!("d011cf68001814704b31486b3e4dca6dd3fb6733dfd6f4509254c02802a9fc08"),
    ),
    (
        "lift_rv32im_v2_16.zkr",
        digest!("edec36426fcf091a0c099b52515e3f06da71cf3054d55f20b40fb756cd8f0023"),
    ),
    (
        "lift_rv32im_v2_17.zkr",
        digest!("7a1d6070ad78ee1335acd163aa92e55e456b2f5f9ff3236b23865f67daba8a53"),
    ),
    (
        "lift_rv32im_v2_18.zkr",
        digest!("a4fb1972d999bb76df9d654768fd626825abf462055f93027cbcd3047b74a949"),
    ),
    (
        "lift_rv32im_v2_19.zkr",
        digest!("1540d155f0afe829b4c7631f1079105c7ad6474088fb83060fcae60479bb2c71"),
    ),
    (
        "lift_rv32im_v2_20.zkr",
        digest!("5bc1805599afab164f66b843a7eaca540c65bf7126a1cc71cb1556174c089020"),
    ),
    (
        "lift_rv32im_v2_21.zkr",
        digest!("b167f9660a5b4b22e2219f0b25e6e951c38eaa5a19a17e44a32af664a444ac13"),
    ),
    (
        "lift_rv32im_v2_22.zkr",
        digest!("65d9ba75964b8202fe46ce5e1883f47424821f680a263f13112e822a70907013"),
    ),
    (
        "lift_rv32im_v2_23.zkr",
        digest!("3400f35728a994077547951e31b926113803b307873e0121774ab66cb1002434"),
    ),
    (
        "lift_rv32im_v2_24.zkr",
        digest!("4d6fc344c2280b6201e5df16865a8c0a10ae996c1cbfef41c2d4843e82d0c857"),
    ),
    (
        "lift_rv32im_v2_povw_14.zkr",
        digest!("15100f6231bf8d5f27e4411e0ec2d33e4c2d772d8a2aff0e56053839eb7b8223"),
    ),
    (
        "lift_rv32im_v2_povw_15.zkr",
        digest!("140c0047786d224e99236941cd3a073237f20e6caf16e9484981d93b79c98304"),
    ),
    (
        "lift_rv32im_v2_povw_16.zkr",
        digest!("3a02b55090bfc9043e93bb4b386724459a0dd4355d3a802d4710302d3380d20f"),
    ),
    (
        "lift_rv32im_v2_povw_17.zkr",
        digest!("38ce8455dca0640aa40a54257efdf114017d066e058c4943ca40eb670b3ee90c"),
    ),
    (
        "lift_rv32im_v2_povw_18.zkr",
        digest!("d0b6d0176ce5265c9df4a33eb634b74ef0bd85326998fd676de5da5eb325be0c"),
    ),
    (
        "lift_rv32im_v2_povw_19.zkr",
        digest!("72004d36267ad07795a6cb5972a8086f3cc33e0a472adb21c66bbf51af7f7d37"),
    ),
    (
        "lift_rv32im_v2_povw_20.zkr",
        digest!("35a5c96f452bd64d3c4b9c565bc9ce43dce8121211b77c63a5ce793ae6a23e4d"),
    ),
    (
        "lift_rv32im_v2_povw_21.zkr",
        digest!("6dd5783a7a45483e4e6f473234b7940f859795745e31f9745ebcff30ad5d3d6d"),
    ),
    (
        "lift_rv32im_v2_povw_22.zkr",
        digest!("4acbae6c99967f25cd967b58d13b5a61f39b623654e810668a27a871846b370b"),
    ),
    (
        "lift_rv32im_v2_povw_23.zkr",
        digest!("bb88fc38b6aa185e287e5b543634665f80f2be3e78cd9366e6720a3eaeac2171"),
    ),
    (
        "lift_rv32im_v2_povw_24.zkr",
        digest!("aaaf30512c2e3b23fc95b726e09fe653f5a0aa3c1631160c65e2a03add12f828"),
    ),
    (
        "resolve.zkr",
        digest!("f8d1a9137a554402c2d05f3508c41642dde583520e481319042a4655695f8a51"),
    ),
    (
        "resolve_povw.zkr",
        digest!("bace71573d8ede518baea63d8abcc20e75e35067f01daa45b675260464f38506"),
    ),
    (
        "resolve_unwrap_povw.zkr",
        digest!("2e4c4b5553ce1f454c03734c72a5f7180361cc17b49ab426c2c3a005b8dad709"),
    ),
    (
        "test_recursion_circuit.zkr",
        digest!("6d55102aa73086602f7039412200124bdec91f0c497c606f9aa09040403e030b"),
    ),
    (
        "union.zkr",
        digest!("dd82c51235f2d871e1c95174ab99b96124fc8621d6e4666e58a4676385d1674e"),
    ),
    (
        "unwrap_povw.zkr",
        digest!("42bd680f1fd01b54cd9b12030c2b393a195fbb03b06b8b09c73ed84f663f4043"),
    ),
];

/// Control IDs for included recursion programs (ZKRs), using SHA-256.
pub const SHA256_CONTROL_IDS: [(&str, Digest); 32] = [
    (
        "identity.zkr",
        digest!("ed79a47144cc26a5a0c7b6fda9992471643a5aa14f04ded304b3456b7f282a0f"),
    ),
    (
        "join.zkr",
        digest!("34440f0ed57b6d90d3a25d3528eb424fb655319c91df364687234880b4c773b7"),
    ),
    (
        "join_povw.zkr",
        digest!("3c74870ec4352fbe085debb68c5fff40a42d8cb5c4b63bc59e09835d0a2b60a9"),
    ),
    (
        "join_unwrap_povw.zkr",
        digest!("7e147c2daac687fd1725897347baced9efb1b44602cccd7c7d5bcfe9b089dfba"),
    ),
    (
        "lift_rv32im_v2_14.zkr",
        digest!("51f8fe378bd3794e3161dde7133747f59e9732e2d35611265f1cfc70415c20f4"),
    ),
    (
        "lift_rv32im_v2_15.zkr",
        digest!("764278af6a463c0524783fab40cbc3b7bdd987425255f6c359c04a459e866230"),
    ),
    (
        "lift_rv32im_v2_16.zkr",
        digest!("f10cbe9aff3b2a4cf4e1ab395141e00e49e673da8cdeefe468a936744980ad33"),
    ),
    (
        "lift_rv32im_v2_17.zkr",
        digest!("e3857ae7614af13a311f78ad833a594193e4f5796a5f884a41d1ce7a17040ae9"),
    ),
    (
        "lift_rv32im_v2_18.zkr",
        digest!("1295b74672ee1b93aedf1d68021628a1f97a426d5f98ae4ac7cbd3758cb5f00d"),
    ),
    (
        "lift_rv32im_v2_19.zkr",
        digest!("37753591114bd545e158c3880baaa52a184e1eece8e1deeb9a218cb93c871c2c"),
    ),
    (
        "lift_rv32im_v2_20.zkr",
        digest!("31ca61a2fab0747a0f2c23a0cb3c4cdf7d75dd62f82483b7161eeb33e2f83612"),
    ),
    (
        "lift_rv32im_v2_21.zkr",
        digest!("3172d85fe4d7b357f4c44eecaa3b8d89781a1ec230ba3337272a341d951f2d7c"),
    ),
    (
        "lift_rv32im_v2_22.zkr",
        digest!("55eef0a220766b4968014c361c99c8f2f592913fd8bb951eac45e95f156ed812"),
    ),
    (
        "lift_rv32im_v2_23.zkr",
        digest!("10529295fc035b0ed403fe4c8d597a771ab458db6acbf6aaf50c306d4eb58105"),
    ),
    (
        "lift_rv32im_v2_24.zkr",
        digest!("16aac86681c36d32f2f9bd296de6f29cdc1805d7c5c6081b0e87e83b0f2a4dd8"),
    ),
    (
        "lift_rv32im_v2_povw_14.zkr",
        digest!("2f51328c86915a580c1f310e798c785663455f7079ad9180d0f9992d486bfbae"),
    ),
    (
        "lift_rv32im_v2_povw_15.zkr",
        digest!("3c1af8169c2cdfe6929196abe5081302dd05b39345bf345d79e4a11e04d81b7c"),
    ),
    (
        "lift_rv32im_v2_povw_16.zkr",
        digest!("316e23aed1e0ed3d40e7d05284a1d8da03f0a98b651bca239f8e03744a282312"),
    ),
    (
        "lift_rv32im_v2_povw_17.zkr",
        digest!("ba28882926765be9c04c49ef4165777ab2c1c28808bd44176867e72a749b0e57"),
    ),
    (
        "lift_rv32im_v2_povw_18.zkr",
        digest!("fa4862e0eb738da7007d9db412695fc11f1b091528f6937674e63e6ce9b1d450"),
    ),
    (
        "lift_rv32im_v2_povw_19.zkr",
        digest!("5529300b4e217a81308b32f745fe8d2a7f90d513a1cbd236413eaa1e9a7a7e1b"),
    ),
    (
        "lift_rv32im_v2_povw_20.zkr",
        digest!("fc3ebc933b72dd467590ba9373aa80cf2958bb5403a57c92e570a27f1d22934e"),
    ),
    (
        "lift_rv32im_v2_povw_21.zkr",
        digest!("4213293d91251a103ef897e1250d419817ac4fbf6d11834470d8c9de3cf52427"),
    ),
    (
        "lift_rv32im_v2_povw_22.zkr",
        digest!("d0aca187cfbda5dc6e5aadc0ca125af7afc6aed1604d54c93d4ec8ecae357353"),
    ),
    (
        "lift_rv32im_v2_povw_23.zkr",
        digest!("d41a4d937b539bc90418f613c7456221a1ccd416a771e146021d2ca2a0904e88"),
    ),
    (
        "lift_rv32im_v2_povw_24.zkr",
        digest!("959bbf7fc42f337089765db8d21c2efabc972a767701ff52ae7fade68c742f27"),
    ),
    (
        "resolve.zkr",
        digest!("9789b9b7cf8bbcb01f80c172b1c80c5f71d8250a11403c1e6d697c24be76fa89"),
    ),
    (
        "resolve_povw.zkr",
        digest!("d7eaa0de32bdedc32aa305c96511ff0a29a34e2ca7d8bd82837d99ca65aa188c"),
    ),
    (
        "resolve_unwrap_povw.zkr",
        digest!("8480835d6d92db608d34a1e5974a1e171ae4b89a745cdd2134251c9eb4bf0364"),
    ),
    (
        "test_recursion_circuit.zkr",
        digest!("3c7b9195e051f01d9dc21d96a1dd26c7035bc225511a715cf8c7ba83f8df7687"),
    ),
    (
        "union.zkr",
        digest!("b1f99b50bd2ec62dc297d400e36ae0641bce3e161d97261887b0d87e5c2015f3"),
    ),
    (
        "unwrap_povw.zkr",
        digest!("d57e411156fe24e5fc500d6a327107d52f3f6b935c26e454366037214a85836b"),
    ),
];
