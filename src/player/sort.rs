// in this file, we have the funcationality of sorting through our current playlist and find the best match for user input
// there are also 2 main sorts, one sorts author / title, the other sorts album (if album sort is choosen as best match for user input, shuffle = false, count = first song of the album)
// quite inspired by helix's regex
use crate::db::fetch::{get_all_from_playlist, get_all_main};
use crate::types::{AppError, PungeMusicObject, ShuffleType};
use log::debug;
use rand::seq::SliceRandom;

use regex::Regex;

fn search_string(to_search: String, pattern: String) -> bool {
    let regex = Regex::new(&pattern).unwrap();
    regex.is_match(to_search.as_str())
}

fn create_new_pattern(input: String) -> String {
    let words = input.split(' ').collect::<Vec<&str>>();
    let mut patt = String::from("(?i)");
    for word in words {
        patt.push_str(format!("(.*{})", word).as_str());
    }
    patt
}

fn get_value_of_found(search_string: String, letters: String) -> u8 {
    // should probably divide total chars in search string, so you can actually find kendrick lamar - i through search
    // only does title + author rn
    let search_string = search_string.to_lowercase();
    let search_letters: Vec<char> = letters.chars().collect();
    let mut score: u8 = 0;
    let mut active_letter = 0;
    let mut streak = false;
    for letter in search_string.chars() {
        if active_letter >= search_letters.len() {
            // ignore
        } else if letter == search_letters[active_letter] {
            if streak {
                // so if we are on a streak of multiple letters, increase the value
                score += 2;
                active_letter += 1;
            } else {
                // so if this is our first letter being found (not on streak)
                score += 1;
                streak = true;
                active_letter += 1;
            }
        } else {
            // letter does not match
            // skip
            streak = false;
        }
    }
    score
}

// pub async fn get_first_match_from_db(
//     playlist: String,
//     user_string: String,
// ) -> Result<PungeMusicObject, AppError> {
//     // we actually just open a new connection to the db, and if an entry
// }

pub async fn get_values_from_db(
    playlist: String, // uniqueid now
    user_string: String,
) -> Result<PungeMusicObject, AppError> {
    let playlist_values = if playlist == *"main" {
        get_all_main().unwrap()
    } else {
        get_all_from_playlist(playlist.as_str()).unwrap()
    };
    let regex_patt = create_new_pattern(user_string.clone());
    let mut found_values: Vec<(u8, PungeMusicObject)> = Vec::new();
    for music_entry in playlist_values {
        // will always be author - title
        let to_search_string = format!(
            "{} - {}",
            music_entry.author.clone(),
            music_entry.title.clone()
        );
        debug!("searching: {}", &to_search_string);
        if search_string(to_search_string.clone(), regex_patt.clone()) {
            found_values.push((
                get_value_of_found(to_search_string, user_string.clone()),
                music_entry,
            ));
        }
    }
    if found_values.is_empty() {
        return Err(AppError::SearchError("Search was not found".to_string()));
    }
    found_values.sort_by_key(|item| item.0);
    Ok(found_values[0].1.clone())
}

// different shuffle modes..

// shuffle, have a bias towards songs with a higher weight
pub fn shuffle_weight_bias(grabbed: Vec<PungeMusicObject>) -> Vec<PungeMusicObject> {
    // let mut grabbed = get_all_main().unwrap();
    let mut grabbed = grabbed.clone(); // gotta be moronic
    let len = grabbed.len();
    grabbed.sort_unstable_by_key(|x| x.weight);
    let mut rng = rand::thread_rng();
    // divide the list into 6. shuffle those 6 individually, then re-insert back in place
    let mut new = vec![];
    // if total songs are less than 6... bruh. stupid edge case
    if grabbed.len() < 7 {
        grabbed
    } else {
        for chunk in grabbed.chunks_mut(len / 6) {
            chunk.shuffle(&mut rng);
            for k in chunk {
                new.push(k.to_owned())
            }
        }
        new
    }
}

// pure random shuffle, does not matter weight or anything. default choice..
pub fn regular_shuffle(grabbed: Vec<PungeMusicObject>) -> Vec<PungeMusicObject> {
    // let mut grabbed = get_all_main().unwrap();
    let mut grabbed = grabbed.clone(); // chat is this stupid ?
    let mut rng = rand::thread_rng();
    grabbed.shuffle(&mut rng);
    grabbed
}

pub fn cluster_shuffle(mut grabbed: Vec<PungeMusicObject>) -> Vec<PungeMusicObject> {
    // sort of like weighted shuffle, but the 'weight' in this case is just based off the order
    let len = grabbed.len();
    if len <= 1 {
        return grabbed;
    }
    let mut rng = rand::thread_rng();
    // Split into up to 6 balanced clusters while ensuring each cluster has >= 2 songs.
    let num_clusters = (len / 3).clamp(1, 6);
    let base = len / num_clusters;
    let rem = len % num_clusters;
    let mut start = 0;
    for i in 0..num_clusters {
        let size = base + usize::from(i < rem);
        grabbed[start..start + size].shuffle(&mut rng);
        start += size;
    }
    grabbed
}

pub fn apply_shuffle(
    grabbed: Vec<PungeMusicObject>,
    shuffle_type: ShuffleType,
) -> Vec<PungeMusicObject> {
    match shuffle_type {
        ShuffleType::Regular => regular_shuffle(grabbed),
        ShuffleType::WeightBias => shuffle_weight_bias(grabbed),
        ShuffleType::Cluster => cluster_shuffle(grabbed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use std::collections::HashSet;

    fn make_songs(count: usize) -> Vec<PungeMusicObject> {
        let date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        (0..count)
            .map(|i| PungeMusicObject {
                title: format!("Title {i}"),
                author: format!("Author {i}"),
                album: "Album".to_string(),
                features: "none".to_string(),
                length: 180,
                savelocationmp3: format!("{i}.mp3"),
                savelocationjpg: format!("{i}.jpg"),
                datedownloaded: date,
                lastlistenedto: date,
                ischild: false,
                uniqueid: format!("id-{i}"),
                plays: 0,
                weight: (count - i) as i16,
                threshold: 1,
                order: i,
            })
            .collect()
    }

    fn ids(list: &[PungeMusicObject]) -> Vec<String> {
        list.iter().map(|s| s.uniqueid.clone()).collect()
    }

    #[test]
    fn cluster_shuffle_preserves_elements_and_cluster_locality() {
        let songs = make_songs(24);
        let original_ids = ids(&songs);

        let mut saw_different_order = false;
        for _ in 0..20 {
            let shuffled = cluster_shuffle(songs.clone());
            let shuffled_ids = ids(&shuffled);
            assert_eq!(shuffled_ids.len(), original_ids.len());

            let orig_set: HashSet<_> = original_ids.iter().collect();
            let shuf_set: HashSet<_> = shuffled_ids.iter().collect();
            assert_eq!(orig_set, shuf_set);

            for c in 0..6 {
                let start = c * 4;
                let end = start + 4;
                let orig_cluster: HashSet<_> = original_ids[start..end].iter().collect();
                let shuf_cluster: HashSet<_> = shuffled_ids[start..end].iter().collect();
                assert_eq!(orig_cluster, shuf_cluster);
            }

            if shuffled_ids != original_ids {
                saw_different_order = true;
            }
        }
        assert!(saw_different_order, "cluster_shuffle never changed song order");
    }

    #[test]
    fn cluster_shuffle_shuffles_small_and_medium_playlists() {
        for len in [0, 1, 5, 7, 10, 11, 13, 17, 18, 25, 31] {
            let songs = make_songs(len);
            let original_ids = ids(&songs);

            let mut changed = false;
            for _ in 0..50 {
                let shuffled = cluster_shuffle(songs.clone());
                let shuffled_ids = ids(&shuffled);
                assert_eq!(shuffled_ids.len(), len);
                let orig_set: HashSet<_> = original_ids.iter().collect();
                let shuf_set: HashSet<_> = shuffled_ids.iter().collect();
                assert_eq!(orig_set, shuf_set);
                if shuffled_ids != original_ids {
                    changed = true;
                }
            }
            if len >= 2 {
                assert!(
                    changed,
                    "cluster_shuffle did not shuffle playlist of length {len}"
                );
            }
        }
    }

    #[test]
    fn cluster_shuffle_balances_clusters_without_singletons() {
        for len in [13, 17, 31] {
            let songs = make_songs(len);
            let original_ids = ids(&songs);
            let num_clusters = (len / 3).clamp(1, 6);
            let base = len / num_clusters;
            let rem = len % num_clusters;

            let shuffled = cluster_shuffle(songs);
            let shuffled_ids = ids(&shuffled);

            let mut start = 0;
            for i in 0..num_clusters {
                let size = base + usize::from(i < rem);
                assert!(size >= 2, "cluster {i} for len {len} had singleton size {size}");
                let orig_cluster: HashSet<_> = original_ids[start..start + size].iter().collect();
                let shuf_cluster: HashSet<_> = shuffled_ids[start..start + size].iter().collect();
                assert_eq!(orig_cluster, shuf_cluster);
                start += size;
            }
        }
    }

    #[test]
    fn apply_shuffle_routes_cluster_shuffle() {
        let songs = make_songs(24);
        let original_ids = ids(&songs);
        let shuffled = apply_shuffle(songs, ShuffleType::Cluster);
        let shuffled_ids = ids(&shuffled);
        for c in 0..6 {
            let start = c * 4;
            let end = start + 4;
            let orig_cluster: HashSet<_> = original_ids[start..end].iter().collect();
            let shuf_cluster: HashSet<_> = shuffled_ids[start..end].iter().collect();
            assert_eq!(orig_cluster, shuf_cluster);
        }
    }
}
