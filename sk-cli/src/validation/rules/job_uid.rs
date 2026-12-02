use sk_core::prelude::*;

use crate::validation::expand_pod_spec_template;
use crate::validation::validator::{
    Diagnostic,
    Validator,
    ValidatorType,
};

const HELP: &str = r#"Indicates that controler-uid labels, job-name labels, or match selector feilds are present on jobs in the trace.
These will not work as is in the simulation and should be removed"#;

const SKEL_SUGGESTION: &str = r#"
remove(kind == "Job", metadata.labels."batch.kubernetes.io/controller-uid");
remove(kind == "Job", metadata.labels."batch.kubernetes.io/job-name");
remove(kind == "Job", metadata.labels."controller-uid");
remove(kind == "Job", metadata.labels."job-name");
remove(kind == "Job", @pst.selector);
remove(kind == "Job", @pst.metadata.labels."batch.kubernetes.io/controller-uid");
remove(kind == "Job", @pst.metadata.labels."batch.kubernetes.io/job-name");
remove(kind == "Job", @pst.metadata.labels."controller-uid");
remove(kind == "Job", @pst.metadata.labels."job-name");
"#;


#[derive(Default)]
pub struct JobUID {}

// note ~1 because /'s must be escaped
const BAD_LABELS: &[&str] =
    &["batch.kubernetes.io~1controller-uid", "batch.kubernetes.io~1job-name", "controller-uid", "job-name"];
impl Diagnostic for JobUID {
    fn check_next_event(&mut self, event: &TraceEvent, config: &TracerConfig) -> anyhow::Result<Vec<usize>> {
        let mut indices = Vec::new();
        for (i, obj) in event.applied_objs.iter().enumerate() {
            let gvk = GVK::from_dynamic_obj(obj)?;

            let mut search_paths = vec!["@pst/selector".to_string()];
            let labels = BAD_LABELS.iter().map(|label| format!("@pst/labels/{label}"));
            search_paths.extend(labels);
            let matches = BAD_LABELS.iter().any(|&k| obj.labels().contains_key(k))
                || search_paths
                    .iter()
                    .flat_map(|p| expand_pod_spec_template(p, &gvk, config))
                    .any(|p| obj.data.pointer(&p).is_some());
            if matches {
                indices.push(i);
            }
        }

        Ok(indices)
    }
}

pub fn validator() -> Validator {
    Validator {
        type_: ValidatorType::Warning,
        name: "job_uid",
        help: HELP,
        skel_suggestion: SKEL_SUGGESTION,
        diagnostic: Box::new(JobUID::default()),
    }
}
