use anyhow::{Context, Result};
use chrono::{MappedLocalTime, prelude::*};
use osynic_osudb::entity::{
    collection::{collection::Collection, collectiondb::CollectionDB},
    osu::field::modification::Mod,
    scores::{scores::Scores, scoresdb::ScoresDB},
};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

const SPLUS_THRESHOLD: f64 = 99.0;
const S_THRESHOLD: f64 = 98.0;
const APLUS_THRESHOLD: f64 = 96.0;
const A_THRESHOLD: f64 = 94.0;
const BPLUS_THRESHOLD: f64 = 92.0;
const B_THRESHOLD: f64 = 90.0;
const CPLUS_THRESHOLD: f64 = 87.5;
const C_THRESHOLD: f64 = 85.0;
const DPLUS_THRESHOLD: f64 = 82.5;

const DETAILED_GROUPS: &[(&str, &[Rank])] = &[
    ("S", &[Rank::S]),
    ("A", &[Rank::A]),
    ("B", &[Rank::B]),
    ("C", &[Rank::C]),
    ("D", &[Rank::D]),
    ("S +", &[Rank::Splus]),
    ("A +", &[Rank::Aplus]),
    ("B +", &[Rank::Bplus]),
    ("C +", &[Rank::Cplus]),
    ("D +", &[Rank::Dplus]),
];

const COLLAPSED_GROUPS: &[(&str, &[Rank])] = &[
    ("S", &[Rank::Splus, Rank::S]),
    ("A", &[Rank::Aplus, Rank::A]),
    ("B", &[Rank::Bplus, Rank::B]),
    ("C", &[Rank::Cplus, Rank::C]),
    ("D", &[Rank::Dplus, Rank::D]),
];

#[derive(Deserialize, Debug)]
struct Config {
    osu_path: String,
    target_collection_name: String,
    mods: Vec<Mod>,
    obsidian_path: String,
    start_time: StartTime,
}

#[derive(Deserialize, Debug)]
struct StartTime {
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    min: u32,
    sec: u32,
}

impl Config {
    fn modset(&self) -> Vec<u32> {
        let mut bitwise_mods: Vec<u32> = Vec::new();
        for mods in &self.mods {
            let base: u32 = 2;
            let bitwise_modset = base.pow(u32::from(mods.raw()));
            bitwise_mods.push(bitwise_modset);
            bitwise_mods.push(bitwise_modset + 1); // NoFail stands for 1
        }
        bitwise_mods
    }
}
#[derive(Debug, Clone)]
struct Score {
    rank: Rank,
    mods: u32,
    timestamp: DateTime<Local>,
    days_since_start: usize,
}

impl Score {
    const fn new(
        rank: Rank,
        mods: u32,
        timestamp: DateTime<Local>,
        days_since_start: usize,
    ) -> Self {
        Self {
            rank,
            mods,
            timestamp,
            days_since_start,
        }
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug, Clone, Copy, Hash, EnumIter)]
#[repr(usize)]
enum Rank {
    D,
    Dplus,
    C,
    Cplus,
    B,
    Bplus,
    A,
    Aplus,
    S,
    Splus,
}

// If adding ranks update the const groups accordingly
impl Rank {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Splus => "S +",
            Self::S => "S",
            Self::Aplus => "A +",
            Self::A => "A",
            Self::Bplus => "B +",
            Self::B => "B",
            Self::Cplus => "C +",
            Self::C => "C",
            Self::Dplus => "D +",
            Self::D => "D",
        }
    }
}

#[derive(Debug)]
struct DateRank {
    rank_count: HashMap<Rank, i32>,
}

impl DateRank {
    fn new() -> Self {
        let rank_count = Rank::iter().map(|r| (r, 0)).collect();
        Self { rank_count }
    }

    fn add_rank(&mut self, rank: Rank) {
        *self.rank_count.get_mut(&rank).unwrap() += 1;
    }

    fn remove_rank(&mut self, rank: Rank) {
        *self.rank_count.get_mut(&rank).unwrap() -= 1;
    }
}
fn main() -> Result<()> {
    let config_content = fs::read_to_string("config.toml")?;
    let config: Config = toml::from_str(config_content.as_str())?;

    let osu_path = PathBuf::from(&config.osu_path);
    let target_collection_name = &config.target_collection_name;
    let preferred_mods: Vec<u32> = config.modset();

    let collection_db = CollectionDB::from_file(osu_path.join("collection.db"))
        .with_context(|| "failed to load collection.db")?;
    let scores_db = ScoresDB::from_file(osu_path.join("scores.db"))
        .with_context(|| "failed to load scores.db")?;

    let mut target_collection_map: Vec<String> = Vec::new();

    if let Some(collection) = collection_db
        .collections
        .iter()
        .find(|c| c.name.as_deref() == Some(target_collection_name.as_str()))
    {
        target_collection_map.extend(collection.beatmap_hashes.iter().flatten().cloned());
    }

    println!(
        "There is {} maps found in the {} collection",
        target_collection_map.len(),
        target_collection_name
    );

    let start_time_result = Local.with_ymd_and_hms(
        config.start_time.year,
        config.start_time.month,
        config.start_time.day,
        config.start_time.hour,
        config.start_time.min,
        config.start_time.sec,
    );

    let start_time = match start_time_result {
        MappedLocalTime::Single(time) => time,
        MappedLocalTime::Ambiguous(_ealiest, lastest) => {
            eprintln!(
                "Warning: start_time falls in a repeated DST hour; using the later occurrence."
            );
            lastest
        }
        MappedLocalTime::None => {
            anyhow::bail!(
                "Invalid date/time: {:04}-{:02}-{:02} {:02}:{:02}:{:02} doesn't exist because of an invalid date entered or a time skipped by a Daylight saving time transition",
                config.start_time.year,
                config.start_time.month,
                config.start_time.day,
                config.start_time.hour,
                config.start_time.min,
                config.start_time.sec,
            );
        }
    };

    let scores_by_hash: HashMap<String, &Scores> = scores_db
        .beatmaps
        .iter()
        .map(|s| (s.hash.clone().unwrap(), s))
        .collect();
    let mut collection_scores: HashMap<String, Vec<Score>> = HashMap::new();

    for map in target_collection_map {
        if let Some(Scores { scores, .. }) = scores_by_hash.get(&map).copied() {
            let mut replay_after_start_time: Vec<Score> = Vec::new();
            for replay in scores {
                if replay.timestamp >= start_time {
                    let acc = calculate_ctb_accuracy(
                        replay.count_300,
                        replay.count_100,
                        replay.count_50,
                        replay.count_miss,
                        replay.count_katsu,
                    );

                    let replay_local_time = replay.timestamp.with_timezone(&Local);
                    let day_since_start = replay_local_time - start_time;
                    let day_since_hours = usize::try_from(day_since_start.num_hours())
                        .with_context(|| "replay.timestamp >= start_time is aleardy checked above, so day_since_hours has to be positive")?;

                    let date_rounded = day_since_hours.div_ceil(24);
                    let score = Score::new(
                        get_ctb_grade_from_acc(acc),
                        replay.mods.bits(),
                        replay_local_time,
                        date_rounded,
                    );
                    replay_after_start_time.push(score);
                }
            }

            replay_after_start_time.sort_by_key(|s| s.timestamp);
            collection_scores.insert(map.clone(), replay_after_start_time);
        }
    }

    // days since start time

    let day_since = Local::now() - start_time;
    let day_since_hours = u32::try_from(day_since.num_hours())
        .with_context(|| "start time is set later than current time")?;
    let date_rounded = day_since_hours.div_ceil(24);
    let mut days: Vec<DateRank> = Vec::new();

    for _ in 0..=(date_rounded) {
        let new_date_rank = DateRank::new();
        days.push(new_date_rank);
    }

    for replay in collection_scores.values() {
        let mut current_best_rank: Option<Rank> = None;

        for score in replay {
            let score_has_preferred_mod = preferred_mods.contains(&score.mods);
            if !score_has_preferred_mod {
                continue;
            }

            let index = score.days_since_start;

            if let Some(rank_value) = current_best_rank {
                if score.rank > rank_value {
                    for v in days.iter_mut().skip(index) {
                        v.add_rank(score.rank);
                        v.remove_rank(rank_value);
                    }
                    current_best_rank = Some(score.rank);
                }
            } else {
                for v in days.iter_mut().skip(index) {
                    v.add_rank(score.rank);
                }
                current_best_rank = Some(score.rank);
            }
        }
    }

    let chart_collapsed_group = create_obsidian_chart(&days, COLLAPSED_GROUPS);

    let chart_detailed_group = create_obsidian_chart(&days, DETAILED_GROUPS);

    let full_content = format!("{chart_collapsed_group}\n\n\n{chart_detailed_group}");

    let obsidian_path = PathBuf::from(&config.obsidian_path);
    write_to_obsidian_directory(obsidian_path, full_content)?;
    println!("wrote the chart to the specified obsidian path");

    let modified_osu_collection =
        create_sub_collection(collection_db, collection_scores, &preferred_mods);

    modified_osu_collection
        .to_file(osu_path.join("collection.db"))
        .with_context(|| "failed to overwrite collection.db")?;

    println!("collection.db was updated with the new sub_collections");

    Ok(())
}

fn calculate_ctb_accuracy(
    fruits_caught: u16,
    drops_caught: u16,
    droplets_caught: u16,
    fruits_missed: u16,
    droplets_missed: u16,
) -> f64 {
    // division by 0 cannot happen as osu! saved scores must have at least one note

    let result = f64::from(fruits_caught + drops_caught + droplets_caught)
        / f64::from(
            fruits_caught + drops_caught + fruits_missed + droplets_caught + droplets_missed,
        );

    (result * 10000.0).round() / 100.0
}

fn get_ctb_grade_from_acc(acc: f64) -> Rank {
    if acc > SPLUS_THRESHOLD {
        Rank::Splus
    } else if acc > S_THRESHOLD {
        Rank::S
    } else if acc > APLUS_THRESHOLD {
        Rank::Aplus
    } else if acc > A_THRESHOLD {
        Rank::A
    } else if acc > BPLUS_THRESHOLD {
        Rank::Bplus
    } else if acc > B_THRESHOLD {
        Rank::B
    } else if acc > CPLUS_THRESHOLD {
        Rank::Cplus
    } else if acc > C_THRESHOLD {
        Rank::C
    } else if acc > DPLUS_THRESHOLD {
        Rank::Dplus
    } else {
        Rank::D
    }
}

fn create_obsidian_chart(days: &[DateRank], grouping: &[(&str, &[Rank])]) -> String {
    let mut content = String::new();
    content.push_str("```chart \n");
    content.push_str("type: line \n");
    content.push_str("labels: [");

    let labels = (0..days.len())
        .map(|d| format!("\"{d}\""))
        .collect::<Vec<_>>()
        .join(", ");

    content.push_str(&labels);
    content.push_str("] \n");

    content.push_str("series: \n");
    push_series(days, &mut content, grouping);

    content.push_str("```");

    content
}

fn write_to_obsidian_directory(obsidian_path: PathBuf, content: String) -> Result<()> {
    fs::write(obsidian_path, content)?;

    Ok(())
}

fn push_series(days: &[DateRank], content: &mut String, grouping: &[(&str, &[Rank])]) {
    for (label, ranks) in grouping {
        content.push_str("  - title: ");
        content.push_str(label);
        content.push('\n');
        content.push_str("    data: [");
        let data = days
            .iter()
            .map(|d| {
                ranks
                    .iter()
                    .map(|r| d.rank_count.get(r).unwrap())
                    .sum::<i32>()
                    .to_string()
            })
            .collect::<Vec<_>>()
            .join(",");
        content.push_str(&data);
        content.push_str("] \n");
    }
}

fn create_sub_collection(
    mut osu_collection_db: CollectionDB,
    collection_scores: HashMap<String, Vec<Score>>,
    preferred_mods: &[u32],
) -> CollectionDB {
    let mut new_collection: HashMap<&str, Collection> = HashMap::new();

    for rank in Rank::iter() {
        new_collection.insert(
            rank.as_str(),
            Collection {
                name: Some(" ".to_owned() + rank.as_str() + " rank"),
                beatmap_hashes: Vec::new(),
            },
        );
    }

    for (hash, score_vec) in collection_scores {
        let mut current_best_rank: Option<Rank> = None;
        for score in score_vec {
            let score_has_preferred_mod = preferred_mods.contains(&score.mods);
            if !score_has_preferred_mod {
                continue;
            }

            if let Some(rank_value) = current_best_rank {
                if score.rank > rank_value {
                    current_best_rank = Some(score.rank);
                }
            } else {
                current_best_rank = Some(score.rank);
            }
        }
        if let Some(rank) = current_best_rank {
            new_collection
                .get_mut(rank.as_str())
                .unwrap()
                .beatmap_hashes
                .push(Some(hash));
        }
    }

    for (_, collection) in new_collection {
        osu_collection_db.collections.push(collection);
    }

    osu_collection_db
}
