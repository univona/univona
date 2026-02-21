fn main() -> Result<(), Box<dyn std::error::Error>> {
    let proto_files = &[
        "../../protocol/univona/v1/envelope.proto",
        "../../protocol/univona/v1/content.proto",
        "../../protocol/univona/v1/identity.proto",
        "../../protocol/univona/v1/group.proto",
        "../../protocol/univona/v1/receipt.proto",
        "../../protocol/univona/v1/system.proto",
        "../../protocol/univona/v1/channel_policy.proto",
        "../../protocol/univona/v1/p2p.proto",
    ];

    let includes = &["../../protocol"];

    prost_build::compile_protos(proto_files, includes)?;

    // Re-run if any proto file changes
    for proto in proto_files {
        println!("cargo:rerun-if-changed={proto}");
    }

    Ok(())
}
