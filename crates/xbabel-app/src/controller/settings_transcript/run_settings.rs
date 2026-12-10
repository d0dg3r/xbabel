//! What the speech run of «Transkription» uses: «Rechenwerk» (GPU or CPU), «CPU-Kerne» and
//! «Sprache». The GPU is offered only when the build has CUDA and the computer an NVIDIA GPU.

use super::*;

/// «Rechenwerk»: the compute unit of the speech run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscriptCompute {
    /// «Automatisch»: the GPU when it is offered, else the CPU.
    Automatic,
    Gpu,
    Cpu,
}

/// «Sprache» of the speech run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscriptLanguage {
    /// Like the **InterfaceLanguage**.
    Interface,
    German,
    English,
    /// «Automatisch erkennen»: whisper detects the language.
    Detect,
}

impl HubController {
    /// The chosen «Rechenwerk». A stored «GPU» that is not offered here reads «Automatisch».
    pub fn transcript_compute(&self) -> TranscriptCompute {
        match self.config.transcription.compute.as_deref() {
            Some("gpu") if self.transcript_models.usable_gpu().is_some() => TranscriptCompute::Gpu,
            Some("cpu") => TranscriptCompute::Cpu,
            _ => TranscriptCompute::Automatic,
        }
    }

    /// Stores «Rechenwerk» at once.
    pub fn set_transcript_compute(&mut self, compute: TranscriptCompute) -> Result<(), StoreError> {
        let stored = match compute {
            TranscriptCompute::Automatic => None,
            TranscriptCompute::Gpu => Some("gpu".to_string()),
            TranscriptCompute::Cpu => Some("cpu".to_string()),
        };
        if self.config.transcription.compute == stored {
            return Ok(());
        }
        self.config.transcription.compute = stored;
        self.persist_config()
    }

    /// «Automatisch», «GPU» (only when offered) and «CPU», in **Settings** order.
    pub fn transcript_compute_choices(&self) -> Vec<(TranscriptCompute, String)> {
        let automatic = match self.interface_language {
            InterfaceLanguage::German => "Automatisch",
            InterfaceLanguage::English => "Automatic",
        };
        let gpu = self.transcript_models.usable_gpu().is_some();
        [
            Some((TranscriptCompute::Automatic, automatic.to_string())),
            gpu.then(|| (TranscriptCompute::Gpu, "GPU".to_string())),
            Some((TranscriptCompute::Cpu, "CPU".to_string())),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// The GPU the **Hub** found, or why there is none to offer.
    pub fn transcript_gpu_line(&self) -> String {
        let german = self.interface_language == InterfaceLanguage::German;
        let models = &self.transcript_models;
        match (models.cuda_build(), models.gpu_name()) {
            (false, _) if german => "Ohne GPU-Unterstützung gebaut".into(),
            (false, _) => "Build without GPU".into(),
            (true, None) if german => "keine GPU".into(),
            (true, None) => "no GPU".into(),
            (true, Some(name)) => format!("GPU: {name}"),
        }
    }

    /// The chosen «CPU-Kerne»; `None` is «Automatisch». More than this computer has reads
    /// «Automatisch».
    pub fn transcript_cpu_cores(&self) -> Option<u16> {
        self.config
            .transcription
            .cpu_cores
            .filter(|cores| (1..=self.transcript_core_count()).contains(cores))
    }

    /// Stores «CPU-Kerne» at once; `None` is «Automatisch».
    pub fn set_transcript_cpu_cores(&mut self, cores: Option<u16>) -> Result<(), StoreError> {
        if self.config.transcription.cpu_cores == cores {
            return Ok(());
        }
        self.config.transcription.cpu_cores = cores;
        self.persist_config()
    }

    /// «Automatisch», then 1 to all cores of this computer.
    pub fn transcript_cpu_core_choices(&self) -> Vec<(Option<u16>, String)> {
        let automatic = match self.interface_language {
            InterfaceLanguage::German => "Automatisch",
            InterfaceLanguage::English => "Automatic",
        };
        std::iter::once((None, automatic.to_string()))
            .chain((1..=self.transcript_core_count()).map(|cores| (Some(cores), cores.to_string())))
            .collect()
    }

    /// The chosen «Sprache».
    pub fn transcript_language(&self) -> TranscriptLanguage {
        match self.config.transcription.language.as_deref() {
            Some("de") => TranscriptLanguage::German,
            Some("en") => TranscriptLanguage::English,
            Some("detect") => TranscriptLanguage::Detect,
            _ => TranscriptLanguage::Interface,
        }
    }

    /// Stores «Sprache» at once.
    pub fn set_transcript_language(
        &mut self,
        language: TranscriptLanguage,
    ) -> Result<(), StoreError> {
        let stored = match language {
            TranscriptLanguage::Interface => None,
            TranscriptLanguage::German => Some("de".to_string()),
            TranscriptLanguage::English => Some("en".to_string()),
            TranscriptLanguage::Detect => Some("detect".to_string()),
        };
        if self.config.transcription.language == stored {
            return Ok(());
        }
        self.config.transcription.language = stored;
        self.persist_config()
    }

    /// Like the **InterfaceLanguage**, Deutsch, English, «Automatisch erkennen».
    pub fn transcript_language_choices(&self) -> Vec<(TranscriptLanguage, String)> {
        let (interface, detect) = match self.interface_language {
            InterfaceLanguage::German => ("Wie die Oberfläche", "Automatisch erkennen"),
            InterfaceLanguage::English => ("Like the interface", "Detect automatically"),
        };
        vec![
            (TranscriptLanguage::Interface, interface.into()),
            (TranscriptLanguage::German, "Deutsch".into()),
            (TranscriptLanguage::English, "English".into()),
            (TranscriptLanguage::Detect, detect.into()),
        ]
    }

    /// Whether the speech run uses the GPU: «GPU» or «Automatisch», and a GPU is offered.
    pub(in crate::controller) fn transcript_run_gpu(&self) -> bool {
        self.transcript_models.usable_gpu().is_some()
            && self.transcript_compute() != TranscriptCompute::Cpu
    }

    /// CPU threads of the speech run: the chosen cores, or half of them, at least one.
    pub(in crate::controller) fn transcript_run_threads(&self) -> u16 {
        self.transcript_cpu_cores()
            .unwrap_or_else(|| (self.transcript_core_count() / 2).max(1))
    }

    /// Whisper language code of the speech run; `None` detects the language.
    pub(in crate::controller) fn transcript_run_language(&self) -> Option<String> {
        let code = match (self.transcript_language(), self.interface_language) {
            (TranscriptLanguage::Detect, _) => return None,
            (TranscriptLanguage::German, _)
            | (TranscriptLanguage::Interface, InterfaceLanguage::German) => "de",
            (TranscriptLanguage::English, _)
            | (TranscriptLanguage::Interface, InterfaceLanguage::English) => "en",
        };
        Some(code.into())
    }

    /// All cores of this computer, as a core count.
    fn transcript_core_count(&self) -> u16 {
        self.transcript_models
            .cpu_cores()
            .min(usize::from(u16::MAX)) as u16
    }
}

#[cfg(test)]
mod tests;
