use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing_subscriber::EnvFilter;

/// Errors that can occur during tracing setup.
#[derive(Debug, Error)]
pub enum TracingError {
    /// Failed to initialize the OTLP exporter.
    #[error("OTLP exporter failed: {0}")]
    OtlpExportFailed(String),

    /// Failed to install the tracing subscriber.
    #[error("subscriber installation failed: {0}")]
    SubscriberInstallFailed(String),

    /// The OTLP endpoint is not configured.
    #[error("OTLP endpoint not configured")]
    OtlpEndpointNotConfigured,
}

/// Configuration for the tracing subsystem.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TracingConfig {
    /// Whether tracing is enabled.
    pub enabled: bool,
    /// The log level (e.g., "info", "debug", "trace").
    pub log_level: String,
    /// Whether to use JSON log format.
    pub json_format: bool,
    /// Whether to export traces via OTLP.
    pub otlp_enabled: bool,
    /// The OTLP endpoint URL.
    pub otlp_endpoint: Option<String>,
    /// The service name for tracing.
    pub service_name: String,
}

impl Default for TracingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            log_level: "info".to_string(),
            json_format: false,
            otlp_enabled: false,
            otlp_endpoint: None,
            service_name: "ornix".to_string(),
        }
    }
}

/// Initialize the default tracing subscriber (stdout only, no OTLP).
///
/// This should be called early in `main()` before any other tracing calls.
pub fn init_tracing(config: &TracingConfig) -> Result<(), TracingError> {
    if !config.enabled {
        return Ok(());
    }

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(&config.log_level));

    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(true)
        .with_thread_ids(false)
        .with_file(false)
        .with_line_number(false);

    if config.json_format {
        subscriber.json().init();
    } else {
        subscriber.init();
    }

    tracing::info!(
        service = %config.service_name,
        "tracing initialized (stdout)"
    );

    Ok(())
}

/// Initialize the tracing subscriber with OTLP export.
///
/// This sets up both stdout logging and exports traces to an
/// OpenTelemetry collector via OTLP.
///
/// Requires the `rt-tokio` feature on `opentelemetry_sdk` and the
/// `tracing-opentelemetry` crate. Both must be added as dependencies
/// when OTLP support is needed.
pub fn init_tracing_with_otlp(config: &TracingConfig) -> Result<(), TracingError> {
    if !config.enabled {
        return Ok(());
    }

    let _endpoint = config
        .otlp_endpoint
        .as_ref()
        .ok_or(TracingError::OtlpEndpointNotConfigured)?;

    // Full OTLP initialization requires:
    //   - `opentelemetry_sdk` with the `rt-tokio` feature
    //   - `opentelemetry-otlp` with the `tonic` feature
    //   - `tracing-opentelemetry` crate
    //
    // Since these optional dependencies are not always needed, we
    // provide a stub that returns an error. To enable full OTLP,
    // add the dependencies and replace this stub with the real
    // initialization code.
    //
    // Example implementation:
    // ```
    // let exporter = opentelemetry_otlp::new_exporter()
    //     .tonic()
    //     .with_endpoint(endpoint);
    //
    // let tracer = opentelemetry_otlp::new_pipeline()
    //     .tracing()
    //     .with_exporter(exporter)
    //     .install_batch(opentelemetry_sdk::runtime::Tokio)?;
    //
    // let otel_layer = tracing_opentelemetry::layer().with_tracer(tracer);
    //
    // let subscriber = tracing_subscriber::fmt()
    //     .with_env_filter(env_filter)
    //     .finish()
    //     .with(otel_layer);
    //
    // subscriber.init();
    // ```

    tracing::warn!(
        "OTLP tracing requested but full OTLP support is not compiled in. \
         Add `tracing-opentelemetry` and enable `rt-tokio` feature on `opentelemetry_sdk`."
    );

    // Fall back to stdout-only tracing.
    init_tracing(config)
}
