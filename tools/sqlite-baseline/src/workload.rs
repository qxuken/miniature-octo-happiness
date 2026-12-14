//! Forward replay and byte digest independent of the Weekend DB fixture.
use anyhow::{Result, bail};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub struct Work {
    pub commits: u64,
    pub keys: u64,
    pub batch: u64,
    pub payload: u64,
    pub retain_every: u64,
    pub reopens: u64,
}

pub type State = BTreeMap<u64, Vec<u8>>;
pub struct Expected {
    pub current: State,
    pub retained: BTreeMap<u64, State>,
    pub digest: u64,
}

impl Work {
    pub fn validate(self) -> Result<()> {
        // Validate dimensions before any multiplication or division.
        if !(1..=1024).contains(&self.commits)
            || !(1..=256).contains(&self.keys)
            || !(1..=self.keys).contains(&self.batch)
        {
            bail!("workload exceeds the bounded supported range: transactions");
        }
        if !(16..=8192).contains(&self.payload)
            || !(1..=128).contains(&self.reopens)
            || self.retain_every == 0
        {
            bail!("workload exceeds the bounded supported range: payload or schedule");
        }
        // The forward oracle copies all keys into each retained view.
        let view_bytes = self.keys * self.payload;
        let edited_bytes = self.commits * self.batch * self.payload;
        let retained_bytes = self.commits.div_ceil(self.retain_every) * view_bytes;
        if view_bytes > 1024 * 1024
            || edited_bytes > 64 * 1024 * 1024
            || retained_bytes > 64 * 1024 * 1024
        {
            bail!("workload exceeds the bounded supported range: byte budget");
        }
        Ok(())
    }

    pub fn payload(self, key: u64, epoch: u64) -> Vec<u8> {
        let mut bytes = (0..self.payload)
            .map(|offset| ((epoch * 17 + key * 31 + offset) % 251) as u8)
            .collect::<Vec<_>>();
        bytes[..8].copy_from_slice(&epoch.to_le_bytes());
        bytes[8..16].copy_from_slice(&key.to_le_bytes());
        bytes
    }

    pub fn expected(self) -> Expected {
        let mut current = (0..self.keys)
            .map(|key| (key, self.payload(key, 0)))
            .collect::<State>();
        let mut retained = BTreeMap::new();
        for epoch in 1..=self.commits {
            for offset in 0..self.batch {
                let key = (epoch * self.batch + offset) % self.keys;
                current.insert(key, self.payload(key, epoch));
            }
            if epoch % self.retain_every == 0 || epoch == self.commits {
                retained.insert(epoch, current.clone());
            }
        }
        let mut digest = 14_695_981_039_346_656_037_u64;
        let mut feed = |data: &[u8]| {
            for byte in data {
                digest = (digest ^ u64::from(*byte)).wrapping_mul(1_099_511_628_211);
            }
        };
        for (epoch, state) in std::iter::once((&self.commits, &current)).chain(&retained) {
            feed(&epoch.to_le_bytes());
            for (key, data) in state {
                feed(&key.to_le_bytes());
                feed(data);
            }
        }
        Expected {
            current,
            retained,
            digest,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: Work = Work {
        commits: 5,
        keys: 4,
        batch: 1,
        payload: 16,
        retain_every: 2,
        reopens: 1,
    };

    #[test]
    fn dimensions_reject_each_invalid_input_before_size_arithmetic() {
        SMALL.validate().unwrap();
        for work in [
            Work {
                commits: 1025,
                ..SMALL
            },
            Work { keys: 257, ..SMALL },
            Work { batch: 5, ..SMALL },
            Work {
                commits: 0,
                ..SMALL
            },
            Work { keys: 0, ..SMALL },
            Work { batch: 0, ..SMALL },
        ] {
            assert!(
                work.validate()
                    .unwrap_err()
                    .to_string()
                    .ends_with("transactions")
            );
        }
        for work in [
            Work {
                payload: 15,
                ..SMALL
            },
            Work {
                payload: 8193,
                ..SMALL
            },
            Work {
                reopens: 0,
                ..SMALL
            },
            Work {
                reopens: 129,
                ..SMALL
            },
            Work {
                retain_every: 0,
                ..SMALL
            },
        ] {
            assert!(
                work.validate()
                    .unwrap_err()
                    .to_string()
                    .ends_with("payload or schedule")
            );
        }
    }

    #[test]
    fn each_byte_budget_rejects_independently() {
        let full = Work {
            commits: 64,
            keys: 256,
            batch: 256,
            payload: 4096,
            retain_every: 1,
            reopens: 128,
        };
        full.validate().unwrap();
        for work in [
            Work {
                commits: 1,
                payload: 4097,
                ..full
            },
            Work {
                commits: 65,
                retain_every: 2,
                ..full
            },
            Work {
                commits: 65,
                batch: 1,
                ..full
            },
        ] {
            assert!(
                work.validate()
                    .unwrap_err()
                    .to_string()
                    .ends_with("byte budget")
            );
        }
    }

    #[test]
    fn scheduled_and_final_pins_capture_each_inherited_version() {
        let replay = SMALL.expected();
        assert_eq!(
            replay.retained.keys().copied().collect::<Vec<_>>(),
            [2, 4, 5]
        );
        for (epoch, versions) in [(2, [0, 1, 2, 0]), (4, [4, 1, 2, 3]), (5, [4, 5, 2, 3])] {
            for (key, version) in versions.into_iter().enumerate() {
                let key = key as u64;
                assert_eq!(replay.retained[&epoch][&key], SMALL.payload(key, version));
            }
        }
        assert_eq!(replay.current, replay.retained[&5]);
    }

    #[test]
    fn retained_payload_bound_counts_the_partial_final_interval() {
        let mut work = Work {
            commits: 1024,
            keys: 256,
            batch: 1,
            payload: 256,
            retain_every: 1,
            reopens: 1,
        };
        work.validate().unwrap();
        work.payload += 1;
        assert!(work.validate().is_err());

        work.payload = 4096;
        work.retain_every = 7;
        work.commits = 448;
        work.validate().unwrap();
        work.commits += 1;
        assert!(work.validate().is_err());
        work.retain_every = 0;
        assert!(work.validate().is_err());
    }
}
