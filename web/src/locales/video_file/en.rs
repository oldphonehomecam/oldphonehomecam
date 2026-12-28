//! Saving, sharing and deleting a video.

use super::VideoFile;

pub const WORDS: VideoFile = VideoFile {
    delete_failed: "⚠ Couldn't delete: {error}. Try again.",
    delete_this_video_everywhere_it: "Delete this video everywhere? It can't be undone.",
    delete_video: "Delete the {time} video",
    deleted_the_video: "Deleted the {time} video.",
    deleting: "Deleting…",
    getting_the_video_ready: "Getting the video ready: {value}%",
    getting_the_video_ready_0: "Getting the video ready: 0%",
    look_in_your_downloads: "Look in your downloads.",
    make_file_sentence: "Cannot make the file.",
    preparing: "Preparing…",
    ready_tap_share_now: "Ready. Tap Share now.",
    recap_share_title: "{name} {date}",
    save_failed: "⚠ Couldn't save: {error}. Try again.",
    save_video: "Save the {time} video",
    saving: "Saving…",
    share: "Share",
    share_failed: "⚠ Couldn't share: {error}. Try again.",
    share_now: "Share now",
    share_title: "{name} {date} {time}",
    share_video: "Share the {time} video",
    the_file_couldnt_be_made: "the file couldn't be made",
    the_film_is_in_your: "The film is in your downloads.",
    the_picture_is_in_your: "The picture is in your downloads.",
    the_video_is_ready_to: "The video is ready to share.",
    you_can_save_it_when: "You can save it when it's done recording.",
};
