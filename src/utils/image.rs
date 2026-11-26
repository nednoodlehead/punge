// this file contains all of the logic and data related to downloading and processing images
// thumbnails will be trimmed down to 1:1 ratio so they fit in the audio square nicely
// in theory these images will come from the youtube thumbnail, then are processed
use reqwest;
use std::error::Error;
// returns the path to the downloaded thumbnail
pub async fn get_raw_thumbnail_from_link(
    youtube_id: &str,
    dir_path: &str,
) -> Result<String, Box<dyn Error + Send + Sync>> {
    // https://youtube.com/watch?v=NPqDIwWMtxg
    // turns into: https://img.youtube.com/vi/NPqDIwWMtxg/default.jpg
    let url = format!("https://img.youtube.com/vi/{}/default.jpg", youtube_id);
    let file_path = format!("{}{}.jpg", dir_path, youtube_id);

    // already downloaded
    if tokio::fs::try_exists(&file_path).await? {
        return Ok(file_path);
    }

    let response = reqwest::get(&url).await?.error_for_status()?;
    let bytes = response.bytes().await?;

    // only create the file once the download succeeded
    tokio::fs::write(&file_path, &bytes).await?;

    Ok(file_path)
}
// overarching concept:
// images are stored in one of two places
// ./img/temp/ is for thumbnails that are searched via the search function
// ./img/temp/'s contents are cleared each time a search is performed
// ./default/jpg/ for thumbnails that are used for videos!

// pub fn fetch_and_crop_image(youtube_id: &str, dir_path: &str) -> Result<String, ()> {
//     match get_raw_thumbnail_from_link(youtube_id, dir_path) {
//         // new path just dropped
//         Ok(path) => {
//             //jashdj
//         }
//         // the path exists, do we crop ... ?
//         Err(_) => {}
//     }
// }
