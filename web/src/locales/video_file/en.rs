//! Saving, sharing and deleting a video.

use super::VideoFile;

pub const WORDS: VideoFile = VideoFile {
    delete_failed: "⚠ Couldn't delete: {error}. Try again.",
    delete_question: "Delete this video everywhere? It can't be undone.",
    delete_video: "Delete the {time} video",
    deleted_the_video: "Deleted the {time} video.",
    deleting: "Deleting…",
    film_saved: "The film is in your downloads.",
    getting_the_video_ready: "Getting the video ready: {value}%",
    getting_the_video_ready_start: "Getting the video ready: 0%",
    look_in_your_downloads: "Look in your downloads.",
    picture_saved: "The picture is in your downloads.",
    preparing: "Preparing…",
    ready_tap_share_now: "Ready. Tap Share now.",
    ready_to_share: "The video is ready to share.",
    recap_share_title: "{name} {date}",
    save_after_recording: "You can save it when it's done recording.",
    save_failed: "⚠ Couldn't save: {error}. Try again.",
    save_video: "Save the {time} video",
    saving: "Saving…",
    share: "Share",
    share_failed: "⚠ Couldn't share: {error}. Try again.",
    share_now: "Share now",
    share_title: "{name} {date} {time}",
    share_video: "Share the {time} video",
};
