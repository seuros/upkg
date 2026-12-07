use std::sync::Arc;

use crate::core::network::download::{DownloadProgressCallback, DownloadRequest, DownloadResult};
use crate::core::progress::{InstallProgress, ProgressCallback};
use crate::types::{Error, Formula, InstallMethod, SelectedBottle};

use super::{ExecuteResult, InstallPlan, Installer, MAX_CORRUPTION_RETRIES, PlannedInstall};

impl Installer {
    async fn extract_with_retry(
        &self,
        download: &DownloadResult,
        formula: &Formula,
        bottle: &SelectedBottle,
        progress: Option<DownloadProgressCallback>,
    ) -> Result<std::path::PathBuf, Error> {
        let mut blob_path = download.blob_path.clone();
        let mut last_error = None;

        for attempt in 0..MAX_CORRUPTION_RETRIES {
            match self.store.ensure_entry(&bottle.sha256, &blob_path) {
                Ok(entry) => return Ok(entry),
                Err(Error::StoreCorruption { message }) => {
                    self.downloader.remove_blob(&bottle.sha256);

                    if attempt + 1 < MAX_CORRUPTION_RETRIES {
                        eprintln!(
                            "    Corrupted download detected for {}, retrying ({}/{})...",
                            formula.name,
                            attempt + 2,
                            MAX_CORRUPTION_RETRIES
                        );

                        let request = DownloadRequest {
                            url: bottle.url.clone(),
                            sha256: bottle.sha256.clone(),
                            name: formula.name.clone(),
                        };

                        match self
                            .downloader
                            .download_single(request, progress.clone())
                            .await
                        {
                            Ok(new_path) => {
                                blob_path = new_path;
                            }
                            Err(e) => {
                                last_error = Some(e);
                                break;
                            }
                        }
                    } else {
                        last_error = Some(Error::StoreCorruption {
                            message: format!(
                                "{message}\n\nFailed after {MAX_CORRUPTION_RETRIES} attempts. The download may be corrupted at the source."
                            ),
                        });
                    }
                }
                Err(e) => {
                    last_error = Some(e);
                    break;
                }
            }
        }

        Err(last_error.unwrap_or_else(|| Error::StoreCorruption {
            message: "extraction failed with unknown error".to_string(),
        }))
    }

    async fn install_bottle(
        &self,
        item: &PlannedInstall,
        download: &DownloadResult,
        progress: Option<DownloadProgressCallback>,
        report: &impl Fn(InstallProgress),
    ) -> Result<std::path::PathBuf, Error> {
        let InstallMethod::Bottle(ref bottle) = item.method else {
            unreachable!()
        };
        let name = &item.formula.name;
        let version = item.formula.effective_version();

        report(InstallProgress::UnpackStarted { name: name.clone() });

        let store_entry = self
            .extract_with_retry(download, &item.formula, bottle, progress)
            .await?;
        let keg_path = self.cellar.materialize(name, &version, &store_entry)?;

        report(InstallProgress::UnpackCompleted { name: name.clone() });

        if let Err(e) = self.finalize_keg(
            &keg_path,
            &item.install_name,
            name,
            &version,
            &bottle.sha256,
            &item.formula.post_install_steps,
        ) {
            Self::cleanup_materialized(&self.cellar, name, &version);
            return Err(e);
        }
        Ok(keg_path)
    }

    #[cfg(test)]
    pub async fn execute(&mut self, plan: InstallPlan, link: bool) -> Result<ExecuteResult, Error> {
        self.execute_with_progress(plan, link, None).await
    }

    pub async fn execute_with_progress(
        &mut self,
        plan: InstallPlan,
        link: bool,
        progress: Option<Arc<ProgressCallback>>,
    ) -> Result<ExecuteResult, Error> {
        let report = |event: InstallProgress| {
            if let Some(ref cb) = progress {
                cb(event);
            }
        };

        let (bottle_items, source_items): (Vec<_>, Vec<_>) = plan
            .items
            .into_iter()
            .partition(|item| matches!(item.method, InstallMethod::Bottle(_)));

        if bottle_items.is_empty() && source_items.is_empty() {
            return Ok(ExecuteResult { installed: 0 });
        }

        let mut installed = 0usize;
        let mut error: Option<Error> = None;

        // Refuse unsupported source formulas before any bottle (including
        // build dependencies) is downloaded or linked, so a rejection leaves
        // the system untouched instead of installing half a closure.
        self.preflight_source_items(&source_items).await?;

        if !bottle_items.is_empty() {
            let requests: Vec<DownloadRequest> = bottle_items
                .iter()
                .map(|item| {
                    let InstallMethod::Bottle(ref bottle) = item.method else {
                        unreachable!()
                    };
                    DownloadRequest {
                        url: bottle.url.clone(),
                        sha256: bottle.sha256.clone(),
                        name: item.formula.name.clone(),
                    }
                })
                .collect();

            let download_progress: Option<DownloadProgressCallback> = progress.clone().map(|cb| {
                Arc::new(move |event: InstallProgress| {
                    cb(event);
                }) as DownloadProgressCallback
            });

            let mut rx = self
                .downloader
                .download_streaming(requests, download_progress.clone());

            while let Some(result) = rx.recv().await {
                match result {
                    Ok(download) => {
                        let item = &bottle_items[download.index];
                        match self
                            .install_bottle(item, &download, download_progress.clone(), &report)
                            .await
                        {
                            Ok(keg_path) => {
                                // A failed global link still leaves the keg installed.
                                if let Err(e) =
                                    self.link_installed_keg(item, &keg_path, link, &report)
                                {
                                    error = Some(e);
                                }
                                installed += 1;
                            }
                            Err(e) => error = Some(e),
                        }
                    }
                    Err(e) => {
                        error = Some(e);
                    }
                }
            }
        }

        for item in &source_items {
            let InstallMethod::Source(ref build_plan) = item.method else {
                unreachable!()
            };

            report(InstallProgress::UnpackStarted {
                name: item.formula.name.clone(),
            });

            match self
                .install_from_source(item, build_plan, link, &report)
                .await
            {
                Ok(()) => installed += 1,
                Err(e) => {
                    error = Some(e);
                    continue;
                }
            }
        }

        if let Some(e) = error {
            return Err(e);
        }

        Ok(ExecuteResult { installed })
    }
}
