use iso::lighting::BakePhase;
use iso::testbed::{ArmadaScenes, Report, ReportEntity, ReportPlayer, SceneRun, ScriptFrame};

use super::SceneFile;

/// The name a report gives a phase of the day.
pub(crate) const fn phase_name(phase: BakePhase) -> &'static str {
    match phase {
        BakePhase::Dawn => "dawn",
        BakePhase::Morning => "morning",
        BakePhase::Day => "day",
        BakePhase::Afternoon => "afternoon",
        BakePhase::Sunset => "sunset",
        BakePhase::Dusk => "dusk",
        BakePhase::Night => "night",
    }
}

/// A scripted run: what it has come to so far, and the scene it goes by.
pub(crate) struct ScriptRun {
    run: SceneRun<ArmadaScenes>,
    file: SceneFile,
}

impl ScriptRun {
    /// A run of the steps of `file`, which writes where it says.
    pub(crate) fn new(file: &SceneFile) -> Self {
        Self {
            run: SceneRun::new(&file.scene),
            file: file.clone(),
        }
    }

    /// The frame to take now, recording anything the script had to say about it.
    pub(crate) fn frame(&mut self, lit: bool) -> ScriptFrame {
        self.run.frame(lit).into()
    }

    /// Records something worth reporting.
    pub(crate) fn note(&mut self, text: impl Into<String>) {
        self.run.note(text);
    }

    /// Keeps what is on screen as the shots `names`, or records why it could not.
    pub(crate) fn keep_shots(&mut self, names: &[String]) {
        for name in names {
            match self.file.keep_shot(name) {
                Ok(()) => self.run.kept(name),
                Err(reason) => self.run.note(reason),
            }
        }
    }

    /// The report of the run as it stands, for the state the client reads off the world.
    pub(crate) fn report(
        &self,
        player: Option<ReportPlayer>,
        entities: Vec<ReportEntity>,
        phase: &str,
    ) -> Report {
        Report {
            player,
            entities,
            phase: phase.to_owned(),
            ..self.run.report()
        }
    }

    /// Writes the report of a finished run, warning rather than failing when it cannot.
    pub(crate) fn conclude(&self, report: &Report) {
        if let Err(reason) = self.file.keep_report(report) {
            eprintln!("warning: could not write the report: {reason}");
        }
    }
}

#[cfg(test)]
#[path = "run.test.rs"]
mod tests;
