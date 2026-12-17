use std::path::PathBuf;

use clap::{ArgGroup, Parser, ValueEnum};

#[derive(Clone, Debug, Eq, PartialEq, ValueEnum)]
enum ApplyUpdateAction {
    #[value(name = "proceed")]
    Proceed,
    #[value(name = "awaitNextAction")]
    AwaitNextAction,
    #[value(name = "discontinue")]
    Discontinue,
}

#[derive(Clone, Debug, Eq, PartialEq, ValueEnum)]
enum QueryImageStatus {
    #[value(name = "updateAvailable")]
    UpdateAvailable,
    #[value(name = "busy")]
    Busy,
    #[value(name = "updateNotAvailable")]
    UpdateNotAvailable,
}

#[derive(Clone, Debug, Eq, PartialEq, ValueEnum)]
enum UserConsentState {
    #[value(name = "granted")]
    Granted,
    #[value(name = "denied")]
    Denied,
    #[value(name = "deferred")]
    Deferred,
}

/// Native Rust Matter OTA Software Update Provider.
///
/// CLI-compatible with the Linux chip-ota-provider-app example from the
/// Matter SDK (examples/ota-provider-app/linux).
#[derive(Debug, Parser)]
#[command(
    name = "otacrab-provider",
    version,
    about,
    group(ArgGroup::new("image").args(["filepath", "ota_image_list"]).required(true))
)]
struct Args {
    /// Value for the `Action` field in the first `ApplyUpdateResponse`.
    /// For all subsequent responses, proceed is used.
    #[arg(short = 'a', long, value_name = "ACTION")]
    apply_update_action: Option<ApplyUpdateAction>,

    /// If supplied, `UserConsentNeeded` in the `QueryImageResponse` is true.
    #[arg(short = 'c', long)]
    user_consent_needed: bool,

    /// Path to a file containing an OTA image.
    #[arg(short = 'f', long, value_name = "FILE")]
    filepath: Option<PathBuf>,

    /// Value for the `ImageURI` field in the `QueryImageResponse`.
    #[arg(short = 'i', long, value_name = "URI")]
    image_uri: Option<String>,

    /// Path to a file containing a list of OTA images (JSON).
    #[arg(short = 'o', long, value_name = "FILE")]
    ota_image_list: Option<PathBuf>,

    /// Value for the `DelayedActionTime` field in the first `ApplyUpdateResponse`.
    #[arg(short = 'p', long, value_name = "SECONDS")]
    delayed_apply_action_time_sec: Option<u64>,

    /// Value for the `Status` field in the first `QueryImageResponse`.
    #[arg(short = 'q', long, value_name = "STATUS")]
    query_image_status: Option<QueryImageStatus>,

    /// Value for the `DelayedActionTime` field in the first `QueryImageResponse`.
    #[arg(short = 't', long, value_name = "TIME")]
    delayed_query_action_time_sec: Option<u64>,

    /// The user consent state for the first `QueryImageResponse`.
    #[arg(short = 'u', long, value_name = "STATE")]
    user_consent_state: Option<UserConsentState>,

    /// Number of times to ignore the `QueryImage` command without responding.
    #[arg(short = 'x', long, value_name = "COUNT")]
    ignore_query_image: Option<u32>,

    /// Number of times to ignore the `ApplyUpdate` request without responding.
    #[arg(short = 'y', long, value_name = "COUNT")]
    ignore_apply_update: Option<u32>,

    /// Poll interval for the BDX transfer, in milliseconds.
    #[arg(short = 'P', long, value_name = "MS")]
    poll_interval: Option<u64>,

    /// Standard Matter device args, accepted for subprocess compatibility with
    /// python-matter-server, which invokes the provider as
    /// `chip-ota-provider-app --passcode P --discriminator D --secured-device-port 0 --KVS PATH --filepath FILE`.
    ///
    /// Setup passcode of the ephemeral provider node.
    #[arg(long, value_name = "PASSCODE")]
    passcode: Option<u32>,

    /// Long discriminator of the ephemeral provider node.
    #[arg(long, value_name = "DISCRIMINATOR")]
    discriminator: Option<u16>,

    /// Secured device port (0 = ephemeral).
    #[arg(long, value_name = "PORT")]
    secured_device_port: Option<u16>,

    /// Path to the key-value store file.
    #[arg(long = "KVS", value_name = "PATH")]
    kvs: Option<PathBuf>,
}

fn main() {
    let args = Args::parse();
    eprintln!("otacrab-provider: M0 scaffold, provider logic not yet implemented");
    eprintln!("parsed args: {args:?}");
}
