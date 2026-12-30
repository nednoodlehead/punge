use arc_swap::ArcSwap;
use chrono::{Local, NaiveDate};
use global_hotkey::hotkey::{Code, Modifiers};
use rusqlite::{types::FromSqlError, Error};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use thiserror::Error as terror;
use uuid::Uuid;
// object that will be returned, used to input into the database, this object is the
// object that will be returned from the whole process of deciding what is title, auth, album...

#[derive(Clone)]
pub struct PungeMusicObject {
    pub title: String,
    pub author: String,
    pub album: String,
    pub features: String,
    pub length: u32, // in seconds
    pub savelocationmp3: String,
    pub savelocationjpg: String,
    pub datedownloaded: NaiveDate,
    pub lastlistenedto: NaiveDate,
    pub ischild: bool, // used in reconstruction of lost music that exists in DB
    pub uniqueid: String,
    pub plays: u16,
    pub weight: i16,
    pub threshold: u16,
    pub order: usize,
}

#[derive(Debug, Clone)]
pub enum YouTubeReturn {
    Multiple(Vec<PungeMusicObject>),
    Single(PungeMusicObject),
}

// new requirement for the data passed into a uh, subscription to have the hash impl
#[derive(Clone)]
pub struct Moveable {
    pub data: Arc<ArcSwap<MusicData>>,
}
// satisfying stupid iced rquirement s to types passed into subscription::with()
impl std::hash::Hash for Moveable {
    fn hash<H: Hasher>(&self, _state: &mut H) {
        self.data.load().song_id.clone();
    }
}

#[derive(Clone)]
pub struct DiscordData {
    pub data: Arc<ArcSwap<MusicData>>,
    pub config: Arc<ArcSwap<Config>>,
}
// satisfying stupid iced rquirement s to types passed into subscription::with()
impl std::hash::Hash for DiscordData {
    fn hash<H: Hasher>(&self, _state: &mut H) {
        self.data.load().song_id.clone();
    }
}

#[derive(Clone)]
// more requirement stuff...
pub struct MusicLoopData {
    pub config: Arc<ArcSwap<Config>>,
    pub playlist_name: String,
}
impl std::hash::Hash for MusicLoopData {
    fn hash<H: Hasher>(&self, _state: &mut H) {
        self.playlist_name.clone();
    }
}

#[derive(Clone)]
// more requirement stuff...
pub struct ConfigLoopData {
    pub config: Arc<ArcSwap<Config>>,
}
impl std::hash::Hash for ConfigLoopData {
    fn hash<H: Hasher>(&self, _state: &mut H) {
        "";
    }
}

#[derive(Clone)]
pub struct Playlist {
    pub links: Vec<String>,
    pub title: String,
    pub author: String,
    pub length: u64,
}

// this is the struct for making a playlist within the app. Not to be confused with playlist from youtube
#[derive(Clone)]
pub struct UserPlaylist {
    pub title: String,
    pub description: String,
    pub thumbnail: String, // path to thumbnail
    pub datecreated: NaiveDate,
    pub songcount: usize,
    pub totaltime: String, // updated each time a song is added or removed. in seconds
    pub isautogen: bool,
    pub userorder: u16,
    pub scrollable_offset: iced::widget::scrollable::AbsoluteOffset, // keeps track of where the scrollable position is. we apply it to the primary scrollable
    pub uniqueid: String,
}

impl std::fmt::Display for UserPlaylist {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.title)
    }
}

impl std::fmt::Debug for UserPlaylist {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "title:{} | id: {}", self.title, self.uniqueid)
    }
}

impl PartialEq for UserPlaylist {
    fn eq(&self, other: &Self) -> bool {
        self.uniqueid == other.uniqueid
    }
}

impl UserPlaylist {
    pub fn new(
        title: String,
        description: String,
        thumbnail: String,
        isautogen: bool,
    ) -> UserPlaylist {
        UserPlaylist {
            title,
            description,
            thumbnail,
            datecreated: Local::now().date_naive(),
            songcount: 0,
            totaltime: "0".to_string(),
            isautogen,
            // what is the current number of playlists..?, since this is the newest one..
            userorder: crate::db::fetch::get_num_of_playlists(),
            scrollable_offset: iced::widget::scrollable::AbsoluteOffset::default(),
            uniqueid: Uuid::new_v4().to_string(),
        }
    }
}
impl fmt::Debug for Playlist {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "title: {} \nauthor: {}\nlength: {}\nlinks: {:?}",
            &self.title, &self.author, &self.length, &self.links
        )
    }
}
impl fmt::Debug for PungeMusicObject {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("PungeMusicObject")
            .field("title", &self.title)
            .field("author", &self.author)
            .field("album", &self.album)
            .field("features", &self.features)
            .field("length", &self.length)
            .field("savelocationmp3", &self.savelocationmp3)
            .field("savelocationjpg", &self.savelocationjpg)
            .field("datedownloaded", &self.datedownloaded)
            .field("lastlistenedto", &self.lastlistenedto)
            .field("ischild", &self.ischild)
            .field("uniqueid", &self.uniqueid)
            .field("plays", &self.plays)
            .field("weight", &self.weight)
            .field("threshold", &self.threshold)
            .field("order", &self.order)
            .finish()
    }
}

// wrap the two errors that can arise from database problems into our own custom enum

#[derive(Debug, terror, Clone)]
pub enum DatabaseErrors {
    #[error("File Already Exists")]
    FileExistsError, // used when a song already downloaded
    #[error("UniqueID Already Present in DB")]
    DatabaseEntryExistsError, // used when the unique id is already present in the database
    #[error("Error inserting")]
    FromSqlError(String),
    #[error("All other db errors")]
    Other(String),
}

impl From<String> for DatabaseErrors {
    fn from(s: String) -> Self {
        DatabaseErrors::Other(s)
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)] // nice to have for errors...
pub enum AppError {
    DatabaseError(DatabaseErrors),
    YoutubeError(String), // url, what went wrong
    FfmpegError(String),
    FileError(String),
    InvalidUrlError(String),
    _YouTubeError(String),
    SearchError(String),
}

impl From<DatabaseErrors> for AppError {
    fn from(error: DatabaseErrors) -> Self {
        AppError::DatabaseError(error)
    }
}

use rusty_ytdl::VideoError;
impl From<VideoError> for AppError {
    fn from(e: VideoError) -> Self {
        AppError::YoutubeError(e.to_string())
    }
}

impl From<FromSqlError> for AppError {
    fn from(e: FromSqlError) -> Self {
        AppError::DatabaseError(DatabaseErrors::FromSqlError(e.to_string()))
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(e: Error) -> Self {
        AppError::DatabaseError(DatabaseErrors::FromSqlError(e.to_string()))
    }
}

impl From<rusqlite::Error> for DatabaseErrors {
    fn from(e: Error) -> Self {
        DatabaseErrors::FromSqlError(e.to_string())
    }
}
use crate::gui::messages::{Context, ProgramCommands};
#[derive(Clone, Debug)]
pub struct MusicData {
    // passed from music subscription -> main thread
    pub title: String, // used to updated active songs and whatnot
    pub author: String,
    pub album: String,
    pub thumbnail: String, // path to the thumbnail
    pub song_id: String,
    pub volume: f32,
    pub is_playing: bool,
    pub shuffle: bool,
    pub playlist: String,
    pub threshold: u16,
    pub context: Context, // the context of the message being sent
    pub length: u32,      // seconds, length of song
}

impl MusicData {
    pub fn default(playlist: String) -> Self {
        MusicData {
            title: "".to_string(),
            author: "".to_string(),
            album: "".to_string(),
            thumbnail: "".to_string(),
            song_id: "".to_string(),
            volume: 0.0,
            is_playing: false,
            shuffle: false,
            playlist,
            threshold: 0,
            context: Context::Default,
            length: 0,
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Config {
    // no light mode will be made . final decision
    pub backup_path: String,
    pub mp3_path: String,
    pub jpg_path: String,
    pub static_increment: usize,
    pub static_reduction: usize,
    pub media_path: String, // default location for media
    // this should be all the information needed for serialization. man its ugly
    // i don't think we can go from u32 -> code / modifiers (whole point of hashes anyways?)
    // so we need to include the Code and Modifiers, so we can populate the settings page with
    // correct content. it should stay consistent with what is registered with the manager
    pub keybinds: HashMap<u32, PungeKeyBind>,
    pub shuffle_type: ShuffleType,
    pub idle_strings: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PungeKeyBind {
    pub code: Option<Code>,
    pub mod1: Option<Modifiers>,
    pub mod2: Option<Modifiers>,
    pub command: ProgramCommands,
}

// used in src/yt to move data around in an easier / simpler format
#[derive(Debug, Clone)]
pub struct YouTubeData {
    pub title: String,
    pub author: String,
    pub album: String,
}

impl YouTubeData {
    pub fn new(
        title: impl Into<String>,
        author: impl Into<String>,
        album: impl Into<String>,
    ) -> YouTubeData {
        return YouTubeData {
            title: title.into(),
            author: author.into(),
            album: album.into(),
        };
    }
}

#[derive(Debug, Clone)]
pub struct YouTubeSearchResult {
    pub title: String,
    pub author: String,
    pub views: u64,
    pub duration: Option<String>, // duration of video "10:10", "2:45"
    pub videos: Option<String>,   // format: {} Videos, videos.len()
    pub thumbnail: String,        // path to the thumbnail
    pub link: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Copy, PartialEq, Eq)]
pub enum ShuffleType {
    Regular,    // shuffle the list in place
    WeightBias, // order by weight, divide by 6, shuffle in sections, re-enter in sections
    Cluster,
}
impl ShuffleType {
    pub fn to_string(&self) -> String {
        match self {
            ShuffleType::Regular => "Deck Shuffle".to_string(),
            ShuffleType::Cluster => "Cluster Shuffle".to_string(),
            ShuffleType::WeightBias => "Weighted Shuffle".to_string(),
        }
    }
    pub fn from_str(name: &str) -> Self {
        match name {
            "Deck Shuffle" | "Deck shuffle" | "Normal shuffle" => ShuffleType::Regular,
            "Cluster Shuffle" | "True random" => ShuffleType::Cluster,
            "Weighted Shuffle" | "Weighted" => ShuffleType::WeightBias,
            _ => ShuffleType::Regular, // fail!
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ShuffleType;

    #[test]
    fn shuffle_type_string_roundtrip() {
        for variant in [
            ShuffleType::Regular,
            ShuffleType::WeightBias,
            ShuffleType::Cluster,
        ] {
            assert_eq!(ShuffleType::from_str(&variant.to_string()), variant);
        }
        assert_eq!(ShuffleType::Regular.to_string(), "Deck Shuffle");
        assert_eq!(ShuffleType::WeightBias.to_string(), "Weighted Shuffle");
        assert_eq!(ShuffleType::Cluster.to_string(), "Cluster Shuffle");
        assert_eq!(
            ShuffleType::from_str("Cluster Shuffle"),
            ShuffleType::Cluster
        );
        assert_eq!(
            ShuffleType::from_str("Weighted Shuffle"),
            ShuffleType::WeightBias
        );
        assert_eq!(ShuffleType::from_str("Deck Shuffle"), ShuffleType::Regular);
    }
}
