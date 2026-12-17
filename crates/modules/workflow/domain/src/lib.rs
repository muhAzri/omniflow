//! Workflow domain. `Flow` is the aggregate root: an ordered list of steps that
//! are completed one after another.

use omniflow_kernel::{RuleViolation, UserId};
use uuid::Uuid;

pub const MAX_STEPS: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FlowId(pub Uuid);

impl FlowId {
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub title: String,
    pub done: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlowStatus {
    Draft,
    Active,
    Completed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flow {
    id: FlowId,
    owner: UserId,
    name: String,
    steps: Vec<Step>,
    version: i64,
}

fn title(raw: &str, error: &'static str) -> Result<String, RuleViolation> {
    let value = raw.trim();
    match value.chars().count() {
        1..=120 => Ok(value.to_owned()),
        _ => Err(RuleViolation(error)),
    }
}

impl Flow {
    pub fn create(owner: UserId, name: &str) -> Result<Self, RuleViolation> {
        Ok(Self {
            id: FlowId::generate(),
            owner,
            name: title(name, "Nama alur harus 1 sampai 120 karakter")?,
            steps: Vec::new(),
            version: 0,
        })
    }

    /// Rebuilds an aggregate from storage.
    pub fn restore(
        id: FlowId,
        owner: UserId,
        name: String,
        steps: Vec<Step>,
        version: i64,
    ) -> Self {
        Self {
            id,
            owner,
            name,
            steps,
            version,
        }
    }

    pub fn add_step(&mut self, raw: &str) -> Result<(), RuleViolation> {
        if self.steps.len() >= MAX_STEPS {
            return Err(RuleViolation("Satu alur maksimal 50 langkah"));
        }
        let title = title(raw, "Judul langkah harus 1 sampai 120 karakter")?;
        self.steps.push(Step { title, done: false });
        Ok(())
    }

    /// Steps can only be finished in order.
    pub fn complete_next_step(&mut self) -> Result<(), RuleViolation> {
        let step = self
            .steps
            .iter_mut()
            .find(|s| !s.done)
            .ok_or(RuleViolation("Tidak ada langkah yang perlu diselesaikan"))?;
        step.done = true;
        Ok(())
    }

    pub fn status(&self) -> FlowStatus {
        match self.steps.iter().filter(|s| s.done).count() {
            0 => FlowStatus::Draft,
            done if done == self.steps.len() => FlowStatus::Completed,
            _ => FlowStatus::Active,
        }
    }

    pub fn id(&self) -> FlowId {
        self.id
    }

    pub fn owner(&self) -> UserId {
        self.owner
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// Version that was loaded, used for optimistic locking.
    pub fn version(&self) -> i64 {
        self.version
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flow() -> Flow {
        Flow::create(UserId::generate(), "Persiapan rilis").unwrap()
    }

    #[test]
    fn status_follows_progress() {
        let mut flow = flow();
        assert_eq!(flow.status(), FlowStatus::Draft);
        flow.add_step("Tulis catatan rilis").unwrap();
        flow.add_step("Kirim ke tim").unwrap();

        flow.complete_next_step().unwrap();
        assert_eq!(flow.status(), FlowStatus::Active);
        assert!(flow.steps()[0].done && !flow.steps()[1].done);

        flow.complete_next_step().unwrap();
        assert_eq!(flow.status(), FlowStatus::Completed);
        assert!(flow.complete_next_step().is_err());
    }

    #[test]
    fn step_limit_and_blank_titles_are_rejected() {
        let mut flow = flow();
        assert!(flow.add_step("   ").is_err());
        for n in 0..MAX_STEPS {
            flow.add_step(&format!("Langkah {n}")).unwrap();
        }
        assert!(flow.add_step("Satu lagi").is_err());
    }
}
