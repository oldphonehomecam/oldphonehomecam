//! Text shown by the web app. Each locale supplies the same set of fields.

mod de;
pub(crate) mod en;
mod es;
mod fr;
mod pt;

pub struct Words {
    // Page frame and navigation
    pub main_home_wi_fi: &'static str,
    pub main_leave_without_saving: &'static str,
    pub main_stay: &'static str,
    pub main_unsaved_changes: &'static str,
    pub main_your_changes_in_video_kept: &'static str,
    pub owner_log_in: &'static str,
    pub route_not_found: &'static str,
    pub title_camera_settings: &'static str,
    pub title_camera: &'static str,
    pub title_camera_on: &'static str,
    pub title_home: &'static str,
    pub title_login: &'static str,
    pub title_recap: &'static str,
    pub title_settings: &'static str,

    // Start page
    pub start_at_home_on_the_home: &'static str,
    pub start_cant_connect_right_now: &'static str,
    pub start_check_that_its_on_and: &'static str,
    pub start_check_your_internet: &'static str,
    pub start_connected_again: &'static str,
    pub start_it_films_from_where_it: &'static str,
    pub start_it_films_from_where_it_2: &'static str,
    pub start_it_opens_the_home_computers: &'static str,
    pub start_live_and_the_videos_of: &'static str,
    pub start_log_in_and_this_phone: &'static str,
    pub start_log_in_to_see_them: &'static str,
    pub start_looking_for_your_home: &'static str,
    pub start_no_account: &'static str,
    pub start_not_in_this_browser_yet: &'static str,
    pub start_start_it_again: &'static str,
    pub start_the_camera_on_this_device: &'static str,
    pub start_the_home_computer_isnt_answering: &'static str,
    pub start_try_now: &'static str,
    pub start_turn_an_old_phone_into: &'static str,
    pub start_watch_the_cameras: &'static str,
    pub start_watch_your_cameras: &'static str,
    pub start_what_was_seen_last_until: &'static str,
    pub start_you_left_its_page: &'static str,
    pub start_your_cameras_videos_and_account: &'static str,
    pub start_your_home: &'static str,
    pub start_youre_logged_in: &'static str,
    pub start_youre_on_this_homes_wi: &'static str,

    // Home setup
    pub setup_at_least_10_characters_its: &'static str,
    pub setup_give_your_home_a_name: &'static str,
    pub setup_home: &'static str,
    pub setup_name_of_the_home: &'static str,
    pub setup_now_add_a_camera_an: &'static str,
    pub setup_on_the_same_wi_fi: &'static str,
    pub setup_owner_password: &'static str,
    pub setup_ready: &'static str,
    pub setup_set_up: &'static str,
    pub setup_set_up_your_home: &'static str,
    pub setup_setting_up: &'static str,
    pub setup_show_passwords: &'static str,
    pub setup_that_didnt_work_try_again: &'static str,
    pub setup_the_family_sees_it: &'static str,
    pub setup_the_next_page_says_how: &'static str,
    pub setup_the_same_password_again: &'static str,
    pub setup_the_two_passwords_differ: &'static str,
    pub setup_this_computer_keeps_your_cameras: &'static str,
    pub setup_use_at_least_10_characters: &'static str,
    pub setup_watch_from_your_phone: &'static str,

    // Watch overview and connection
    pub watch_all_of_yesterday: &'static str,
    pub watch_all_today: &'static str,
    pub watch_an_old_android_phone_will: &'static str,
    pub watch_basic: &'static str,
    pub watch_camera_one: &'static str,
    pub watch_camera_other: &'static str,
    pub watch_cant_reach_the_server_right: &'static str,
    pub watch_check_that_its_on_and: &'static str,
    pub watch_check_that_its_on_this: &'static str,
    pub watch_check_your_internet_this_page: &'static str,
    pub watch_connected_again: &'static str,
    pub watch_connecting: &'static str,
    pub watch_connection_lost_reconnecting: &'static str,
    pub watch_create_home_failed: &'static str,
    pub watch_free: &'static str,
    pub watch_home: &'static str,
    pub watch_home_time: &'static str,
    pub watch_install_old_phone_home_camera: &'static str,
    pub watch_is_waiting_for_you_to: &'static str,
    pub watch_live: &'static str,
    pub watch_logged_in_as_the_owner: &'static str,
    pub watch_logged_out: &'static str,
    pub watch_make_your_first_camera: &'static str,
    pub watch_no_cameras: &'static str,
    pub watch_no_cameras_yet: &'static str,
    pub watch_no_videos_yet_today: &'static str,
    pub watch_now: &'static str,
    pub watch_one_moment: &'static str,
    pub watch_plus: &'static str,
    pub watch_put_away_one: &'static str,
    pub watch_put_away_other: &'static str,
    pub watch_read_only: &'static str,
    pub watch_start_it_again: &'static str,
    pub watch_that_camera_isnt_in_this: &'static str,
    pub watch_the_camera_on_this_device: &'static str,
    pub watch_the_connection_was_lost: &'static str,
    pub watch_the_home_computer_isnt_answering: &'static str,
    pub watch_the_home_is_offline: &'static str,
    pub watch_the_videos_as_files_on: &'static str,
    pub watch_this_account_cant_add_any: &'static str,
    pub watch_this_account_keeps_nothing_in: &'static str,
    pub watch_watch_on_your_home_wi: &'static str,
    pub watch_watch_on_your_home_wi_2: &'static str,
    pub watch_you_left_its_page: &'static str,
    pub watch_you_logged_out: &'static str,
    pub watch_your_cameras: &'static str,
    pub watch_your_cameras_old_phone_home: &'static str,
    pub watch_your_login_has_ended_log: &'static str,
    pub watch_your_owner_login_has_ended: &'static str,
    pub watch_your_owner_login_has_ended_2: &'static str,

    // Camera tiles and approval
    pub camera_home_offline: &'static str,
    pub camera_home_offline_heading: &'static str,
    pub camera_joining: &'static str,
    pub camera_joining_heading: &'static str,
    pub camera_never_connected: &'static str,
    pub camera_never_connected_heading: &'static str,
    pub camera_offline_since: &'static str,
    pub camera_offline_since_heading: &'static str,
    pub camera_put_away: &'static str,
    pub camera_put_away_heading: &'static str,
    pub camera_wants_to_join: &'static str,
    pub camera_wants_to_join_heading: &'static str,
    pub tile_add_it: &'static str,
    pub tile_added: &'static str,
    pub tile_adding: &'static str,
    pub tile_join_prompt: &'static str,
    pub tile_joining_2: &'static str,
    pub tile_keep_it_waiting: &'static str,
    pub tile_live_joining: &'static str,
    pub tile_live_never: &'static str,
    pub tile_live_offline: &'static str,
    pub tile_live_plain: &'static str,
    pub tile_live_recording: &'static str,
    pub tile_more_after_it: &'static str,
    pub tile_no_picture_today: &'static str,
    pub tile_no_picture_until: &'static str,
    pub tile_not_mine: &'static str,
    pub tile_offline: &'static str,
    pub tile_recording: &'static str,
    pub tile_that_didnt_work_try_again: &'static str,
    pub tile_the_picture_didnt_load: &'static str,
    pub tile_this_account_cant_add_cameras: &'static str,
    pub tile_turn_away: &'static str,
    pub tile_turn_away_to_ask_again: &'static str,
    pub tile_turned_away: &'static str,
    pub tile_turning_away: &'static str,
    pub tile_wants_to_join: &'static str,
    pub tile_you_can_add_it_at: &'static str,
    pub tile_you_can_add_it_when: &'static str,
    pub tile_you_can_add_it_when_2: &'static str,

    // Camera viewer
    pub view_ann_live: &'static str,
    pub view_ann_playing: &'static str,
    pub view_announce_note: &'static str,
    pub view_buffer_full: &'static str,
    pub view_camera_settings: &'static str,
    pub view_check_that_its_on_and: &'static str,
    pub view_check_that_its_on_and_2: &'static str,
    pub view_connecting: &'static str,
    pub view_connecting_to: &'static str,
    pub view_delete_failed: &'static str,
    pub view_delete_this_video_everywhere_it: &'static str,
    pub view_delete_video: &'static str,
    pub view_deleted_the_video: &'static str,
    pub view_deleting: &'static str,
    pub view_earlier: &'static str,
    pub view_film_camera: &'static str,
    pub view_full_screen: &'static str,
    pub view_getting_the_video_ready: &'static str,
    pub view_getting_the_video_ready_0: &'static str,
    pub view_hasnt_connected_yet: &'static str,
    pub view_is_back: &'static str,
    pub view_is_fine: &'static str,
    pub view_is_offline_it_plays_when: &'static str,
    pub view_is_put_away: &'static str,
    pub view_it_plays_when_the_home: &'static str,
    pub view_it_was_deleted: &'static str,
    pub view_it_was_deleted_to_make: &'static str,
    pub view_its_connected_but_nothing_came: &'static str,
    pub view_its_kept_at_home_and: &'static str,
    pub view_its_kept_on_which_is: &'static str,
    pub view_its_videos_below_play_as: &'static str,
    pub view_later: &'static str,
    pub view_live: &'static str,
    pub view_live_comes_back_when_the: &'static str,
    pub view_live_doesnt_start_by_itself: &'static str,
    pub view_live_stopped: &'static str,
    pub view_live_stops_after_30_minutes: &'static str,
    pub view_live_video_is_off_for: &'static str,
    pub view_live_video_is_off_since: &'static str,
    pub view_loading_the_video: &'static str,
    pub view_look_in_your_downloads: &'static str,
    pub view_make_file_sentence: &'static str,
    pub view_no_videos_from_on: &'static str,
    pub view_not_connected: &'static str,
    pub view_nothing_from_for_8_seconds: &'static str,
    pub view_offline_details: &'static str,
    pub view_offline_since: &'static str,
    pub view_part_of_it_didnt_arrive: &'static str,
    pub view_part_of_this_video_didnt: &'static str,
    pub view_pick_a_video_below_or: &'static str,
    pub view_pick_a_video_below_or_2: &'static str,
    pub view_picture_camera: &'static str,
    pub view_pictures_and_videos_are_back: &'static str,
    pub view_play: &'static str,
    pub view_preparing: &'static str,
    pub view_ready_tap_share_now: &'static str,
    pub view_recap_share_title: &'static str,
    pub view_recording: &'static str,
    pub view_save_failed: &'static str,
    pub view_save_video: &'static str,
    pub view_saved_time: &'static str,
    pub view_saving: &'static str,
    pub view_sends_no_live_video: &'static str,
    pub view_share: &'static str,
    pub view_share_failed: &'static str,
    pub view_share_now: &'static str,
    pub view_share_title: &'static str,
    pub view_share_video: &'static str,
    pub view_status_suffix: &'static str,
    pub view_stop_watching: &'static str,
    pub view_the_camera: &'static str,
    pub view_the_connection_may_be_slow: &'static str,
    pub view_the_day_in_10_seconds: &'static str,
    pub view_the_end_is_missing: &'static str,
    pub view_the_end_is_missing_so: &'static str,
    pub view_the_file_couldnt_be_made: &'static str,
    pub view_the_film_is_in_your: &'static str,
    pub view_the_picture_is_in_your: &'static str,
    pub view_the_picture_stopped: &'static str,
    pub view_the_video_is_ready_to: &'static str,
    pub view_the_video_plays_when_the: &'static str,
    pub view_this_browser_cant_play_these: &'static str,
    pub view_this_browser_cant_play_this: &'static str,
    pub view_this_months_viewing_is_used: &'static str,
    pub view_this_video_didnt_play: &'static str,
    pub view_this_video_is_gone: &'static str,
    pub view_this_video_is_gone_2: &'static str,
    pub view_this_video_is_on: &'static str,
    pub view_this_video_is_on_the: &'static str,
    pub view_this_video_was_deleted: &'static str,
    pub view_try_another_browser_or_save: &'static str,
    pub view_unknown_codec: &'static str,
    pub view_use_the_latest_safari_chrome: &'static str,
    pub view_was_removed: &'static str,
    pub view_went_offline: &'static str,
    pub view_you_can_save_it_when: &'static str,

    // Playback controls
    pub playback_10_s: &'static str,
    pub playback_10_s_2: &'static str,
    pub playback_back_10_seconds: &'static str,
    pub playback_forward_10_seconds: &'static str,
    pub playback_full_screen: &'static str,
    pub playback_pause: &'static str,
    pub playback_play: &'static str,
    pub playback_position: &'static str,
    pub playback_where_in_the_video: &'static str,

    // Day and timeline
    pub day_a_video_is_kept_when: &'static str,
    pub day_all: &'static str,
    pub day_all_cameras: &'static str,
    pub day_camera_off: &'static str,
    pub day_video_label: &'static str,
    pub day_video_playing: &'static str,
    pub day_video_seen: &'static str,
    pub day_days: &'static str,
    pub day_end_missing: &'static str,
    pub day_hour: &'static str,
    pub day_hour_nearest: &'static str,
    pub day_hour_selected: &'static str,
    pub day_hour_status: &'static str,
    pub day_more: &'static str,
    pub day_more_from: &'static str,
    pub day_new_one: &'static str,
    pub day_new_other: &'static str,
    pub day_no_picture: &'static str,
    pub day_no_videos_from_on: &'static str,
    pub day_no_videos_from_yet_today: &'static str,
    pub day_no_videos_on: &'static str,
    pub day_no_videos_yet_today: &'static str,
    pub day_not_connected: &'static str,
    pub day_nothing_from_since_its_offline: &'static str,
    pub day_nothing_moved_or_they_were: &'static str,
    pub day_pick_a_date: &'static str,
    pub day_recording: &'static str,
    pub day_recording_now: &'static str,
    pub day_the_end_is_missing: &'static str,
    pub day_the_videos_didnt_load: &'static str,
    pub day_the_videos_of_didnt_load: &'static str,
    pub day_the_videos_show_when_the: &'static str,
    pub day_times_are_the_homes: &'static str,
    pub day_videos_one: &'static str,
    pub day_videos_other: &'static str,
    pub day_videos_zero: &'static str,
    pub day_videos_zero_inline: &'static str,
    pub seen_bird: &'static str,
    pub seen_bird_inline: &'static str,
    pub seen_other: &'static str,
    pub seen_other_inline: &'static str,
    pub seen_person: &'static str,
    pub seen_person_inline: &'static str,
    pub seen_pet: &'static str,
    pub seen_pet_inline: &'static str,
    pub seen_vehicle: &'static str,
    pub seen_vehicle_inline: &'static str,

    // Daily recap
    pub filename_recap: &'static str,
    pub recap_all_cameras: &'static str,
    pub recap_all_day: &'static str,
    pub recap_camera_off_time: &'static str,
    pub recap_close_the_film: &'static str,
    pub recap_day_seconds_one: &'static str,
    pub recap_day_seconds_other: &'static str,
    pub recap_from: &'static str,
    pub recap_from_the_day: &'static str,
    pub recap_getting_the_film: &'static str,
    pub recap_it_couldnt_be_shared_save: &'static str,
    pub recap_look_in_your_downloads: &'static str,
    pub recap_moment_label: &'static str,
    pub recap_off_for_a_while: &'static str,
    pub recap_play: &'static str,
    pub recap_ready_tap_share_now: &'static str,
    pub recap_share: &'static str,
    pub recap_share_now: &'static str,
    pub recap_share_title: &'static str,
    pub recap_the_days_film: &'static str,
    pub recap_the_file_couldnt_be_made: &'static str,
    pub recap_the_film_didnt_come_try: &'static str,
    pub recap_time_span: &'static str,
    pub recap_until: &'static str,
    pub recap_was_off: &'static str,
    pub recap_was_off_all_day: &'static str,
    pub recap_when: &'static str,
    pub recap_when_2: &'static str,
    pub recap_yesterday: &'static str,
    pub recap_yesterday_seconds_one: &'static str,
    pub recap_yesterday_seconds_other: &'static str,
    pub recap_your_cameras: &'static str,

    // Saved file metadata
    pub saved_camera_count: &'static str,
    pub saved_filmed_by_at_movement_from: &'static str,
    pub saved_recap_of: &'static str,
    pub saved_recording_title: &'static str,
    pub saved_the_day_at_cameras: &'static str,
    pub saved_the_day_at_filmed_by: &'static str,

    // Things to check
    pub health_30_days_after_it_ended: &'static str,
    pub health_a_phone_or_laptop_goes: &'static str,
    pub health_address_on_the_home_wi: &'static str,
    pub health_all_cameras_on: &'static str,
    pub health_and_are_on: &'static str,
    pub health_and_more: &'static str,
    pub health_another_one: &'static str,
    pub health_anyone_on_this_wi_fi: &'static str,
    pub health_are_offline: &'static str,
    pub health_as_fast_as_the_homes: &'static str,
    pub health_battery: &'static str,
    pub health_battery_charging: &'static str,
    pub health_battery_was: &'static str,
    pub health_camera_activity: &'static str,
    pub health_camera_offline_status: &'static str,
    pub health_cameras_are_offline: &'static str,
    pub health_cameras_are_on: &'static str,
    pub health_cameras_dont_record_to_the: &'static str,
    pub health_check_that_its_on_and: &'static str,
    pub health_check_that_its_on_and_2: &'static str,
    pub health_check_that_its_on_and_3: &'static str,
    pub health_check_that_its_on_plugged: &'static str,
    pub health_check_that_nothing_else_uses: &'static str,
    pub health_check_the_homes_internet: &'static str,
    pub health_checking: &'static str,
    pub health_choose_where_to_keep_it: &'static str,
    pub health_cloud_cameras_one: &'static str,
    pub health_cloud_cameras_other: &'static str,
    pub health_connected: &'static str,
    pub health_connected_2: &'static str,
    pub health_connection: &'static str,
    pub health_copies_to_the_cloud: &'static str,
    pub health_couldnt_check: &'static str,
    pub health_disk_retention: &'static str,
    pub health_disk_retention_oldest: &'static str,
    pub health_free_of: &'static str,
    pub health_from_the_homes_last_report: &'static str,
    pub health_has_battery_and_isnt_plugged: &'static str,
    pub health_has_been_offline_since: &'static str,
    pub health_hasnt_connected_yet: &'static str,
    pub health_home_computer: &'static str,
    pub health_how_long_videos_are_kept: &'static str,
    pub health_is_hot: &'static str,
    pub health_is_on: &'static str,
    pub health_it_records_at_lower_quality: &'static str,
    pub health_it_stops_recording_when_the: &'static str,
    pub health_its_battery_was_at_and: &'static str,
    pub health_its_cameras_dont_record_and: &'static str,
    pub health_its_connected_but_sends_none: &'static str,
    pub health_keep_videos_for_fewer_days: &'static str,
    pub health_last_checked: &'static str,
    pub health_last_checked_2: &'static str,
    pub health_last_heard: &'static str,
    pub health_last_heard_2: &'static str,
    pub health_last_movement: &'static str,
    pub health_left_when_its_full_the: &'static str,
    pub health_move_it_out_of_the: &'static str,
    pub health_moved: &'static str,
    pub health_no_movement_yet: &'static str,
    pub health_no_picture_from_since: &'static str,
    pub health_no_picture_yet: &'static str,
    pub health_no_video_is_being_kept: &'static str,
    pub health_none_videos_stay_at_home: &'static str,
    pub health_not_heard_yet: &'static str,
    pub health_not_known_right_now: &'static str,
    pub health_nothing_to_check: &'static str,
    pub health_offline: &'static str,
    pub health_offline_last_heard: &'static str,
    pub health_open: &'static str,
    pub health_phones_and_laptops_go_on: &'static str,
    pub health_picture: &'static str,
    pub health_plug_it_in: &'static str,
    pub health_plug_it_in_and_start: &'static str,
    pub health_put_away: &'static str,
    pub health_running: &'static str,
    pub health_running_started: &'static str,
    pub health_saving_power: &'static str,
    pub health_set_it_on_the_home: &'static str,
    pub health_short_offline: &'static str,
    pub health_space_at_home: &'static str,
    pub health_still_sending_older_videos: &'static str,
    pub health_still_sending_older_videos_to: &'static str,
    pub health_technical_details: &'static str,
    pub health_technical_details_2: &'static str,
    pub health_the_cameras_go_on_recording: &'static str,
    pub health_the_cameras_may_still_work: &'static str,
    pub health_the_home_computer_cant_reach: &'static str,
    pub health_the_home_computer_is_almost: &'static str,
    pub health_the_home_computer_is_full: &'static str,
    pub health_the_main_computer_is_offline: &'static str,
    pub health_the_oldest_video_is_deleted: &'static str,
    pub health_the_owner_can_change_this: &'static str,
    pub health_the_spare_computer_is_offline: &'static str,
    pub health_things_to_check: &'static str,
    pub health_this_account_is_paused: &'static str,
    pub health_this_home_has_no_owner: &'static str,
    pub health_this_months_viewing_is_used: &'static str,
    pub health_took_over: &'static str,
    pub health_try_now: &'static str,
    pub health_turn_it_on_again_it: &'static str,
    pub health_up_to_date: &'static str,
    pub health_videos_in_the_cloud_stay: &'static str,
    pub health_videos_wait_at_home_and: &'static str,
    pub health_waits_for_the_owner: &'static str,
    pub health_waits_for_the_owner_2: &'static str,
    pub health_watching_on_the_home_wi: &'static str,
    pub health_watching_over_the_internet: &'static str,
    pub health_without_it_nothing_takes_over: &'static str,
    pub health_your_plan_ended: &'static str,
    pub home_computer_offline: &'static str,
    pub home_computer_offline_short: &'static str,
    pub home_computer_offline_since: &'static str,

    // Settings page
    pub language_automatic: &'static str,
    pub language_save_error: &'static str,
    pub language_title: &'static str,
    pub prefs_a_linux_computer_at_home: &'static str,
    pub prefs_account: &'static str,
    pub prefs_add_the_first_one: &'static str,
    pub prefs_connected: &'static str,
    pub prefs_copied: &'static str,
    pub prefs_copy: &'static str,
    pub prefs_daily_recap_by_email_off: &'static str,
    pub prefs_daily_recap_by_email_on: &'static str,
    pub prefs_delete: &'static str,
    pub prefs_deleting: &'static str,
    pub prefs_home_deleted: &'static str,
    pub prefs_loading_settings: &'static str,
    pub prefs_logged_in_as_the_owner: &'static str,
    pub prefs_make_a_new_code: &'static str,
    pub prefs_making: &'static str,
    pub prefs_name: &'static str,
    pub prefs_name_saved: &'static str,
    pub prefs_names_home_computer_your_data: &'static str,
    pub prefs_none_cameras_record_straight_to: &'static str,
    pub prefs_off_it_would_go_to: &'static str,
    pub prefs_offline: &'static str,
    pub prefs_rarely_needed: &'static str,
    pub prefs_that_camera_isnt_here_any: &'static str,
    pub prefs_the_home_computer_is_cut: &'static str,
    pub prefs_the_homes_name: &'static str,
    pub prefs_this_homes_name: &'static str,
    pub prefs_time_zone_saved: &'static str,
    pub prefs_times_and_email: &'static str,
    pub prefs_video_times_and_the_daily: &'static str,
    pub prefs_videos: &'static str,
    pub prefs_wants_to_join: &'static str,
    pub prefs_with_its_cameras_and_all: &'static str,
    pub prefs_your_account_was_deleted: &'static str,
    pub prefs_your_login_has_ended_log: &'static str,
    pub settings_computer_code: &'static str,
    pub settings_delete_home_confirm: &'static str,
    pub settings_empty_cameras: &'static str,
    pub settings_home_computer: &'static str,
    pub settings_home_computer_home: &'static str,
    pub settings_recap_email: &'static str,
    pub settings_recap_email_home: &'static str,
    pub settings_timezone: &'static str,
    pub settings_timezone_home: &'static str,
    pub settings_timezone_now: &'static str,

    // Video and camera settings
    pub settings_a_person_a_pet_a: &'static str,
    pub settings_a_video_starts_this_long: &'static str,
    pub settings_age_cloud: &'static str,
    pub settings_age_home: &'static str,
    pub settings_and_goes_on_this_long: &'static str,
    pub settings_as_long_as_possible: &'static str,
    pub settings_as_long_as_possible_days: &'static str,
    pub settings_as_long_heading: &'static str,
    pub settings_as_the_home: &'static str,
    pub settings_as_the_home_2: &'static str,
    pub settings_at_home: &'static str,
    pub settings_at_home_2: &'static str,
    pub settings_at_most_on_each_camera: &'static str,
    pub settings_back_as_it_was: &'static str,
    pub settings_back_as_they_were: &'static str,
    pub settings_between_videos_a_picture_every: &'static str,
    pub settings_camera_max: &'static str,
    pub settings_change_failed: &'static str,
    pub settings_changed_fields: &'static str,
    pub settings_cloud_only_one: &'static str,
    pub settings_cloud_only_other: &'static str,
    pub settings_current_choice: &'static str,
    pub settings_days: &'static str,
    pub settings_days_one: &'static str,
    pub settings_days_other: &'static str,
    pub settings_delete_account_failed: &'static str,
    pub settings_delete_and_save: &'static str,
    pub settings_delete_camera_cloud: &'static str,
    pub settings_delete_cloud: &'static str,
    pub settings_delete_failed: &'static str,
    pub settings_done_on_no_answer: &'static str,
    pub settings_download_failed: &'static str,
    pub settings_drop_home_copies: &'static str,
    pub settings_drop_home_copies_one: &'static str,
    pub settings_drop_home_copies_other: &'static str,
    pub settings_fewer_use_less_space_and: &'static str,
    pub settings_fix_it_if_the_video: &'static str,
    pub settings_fixed_on_its_left_side: &'static str,
    pub settings_fixed_on_its_right_side: &'static str,
    pub settings_fixed_standing_up: &'static str,
    pub settings_fixed_upside_down: &'static str,
    pub settings_for: &'static str,
    pub settings_for_how_long_is_the: &'static str,
    pub settings_go_on_after: &'static str,
    pub settings_high: &'static str,
    pub settings_home_only: &'static str,
    pub settings_how_long_theyre_kept: &'static str,
    pub settings_how_long_videos_are_kept: &'static str,
    pub settings_how_the_picture_is_turned: &'static str,
    pub settings_if_the_picture_is_turned: &'static str,
    pub settings_in_the_cloud: &'static str,
    pub settings_in_the_cloud_2: &'static str,
    pub settings_is_in_now: &'static str,
    pub settings_it_isnt_known_if_this: &'static str,
    pub settings_its_own: &'static str,
    pub settings_its_videos: &'static str,
    pub settings_keeps_its_videos_and_isnt: &'static str,
    pub settings_logout_others_failed: &'static str,
    pub settings_loud: &'static str,
    pub settings_low: &'static str,
    pub settings_low_quality_video: &'static str,
    pub settings_make_code_failed: &'static str,
    pub settings_medium: &'static str,
    pub settings_min: &'static str,
    pub settings_more: &'static str,
    pub settings_name: &'static str,
    pub settings_new_video_camera: &'static str,
    pub settings_new_video_home: &'static str,
    pub settings_no_answer_yet: &'static str,
    pub settings_none: &'static str,
    pub settings_normal: &'static str,
    pub settings_not_connected_right_now_you: &'static str,
    pub settings_not_known_if_it_was: &'static str,
    pub settings_not_saved_for_all: &'static str,
    pub settings_nowhere: &'static str,
    pub settings_nowhere_inline: &'static str,
    pub settings_on_camera_inline: &'static str,
    pub settings_on_each_camera_2: &'static str,
    pub settings_on_the_camera: &'static str,
    pub settings_open: &'static str,
    pub settings_pictures_a_second: &'static str,
    pub settings_pictures_a_second_2: &'static str,
    pub settings_pictures_a_second_seconds_before: &'static str,
    pub settings_pictures_between_videos: &'static str,
    pub settings_put_away: &'static str,
    pub settings_put_away_2: &'static str,
    pub settings_quality: &'static str,
    pub settings_quiet: &'static str,
    pub settings_recap_on: &'static str,
    pub settings_remove: &'static str,
    pub settings_remove_camera: &'static str,
    pub settings_remove_camera_keep: &'static str,
    pub settings_remove_this_camera: &'static str,
    pub settings_removing: &'static str,
    pub settings_resolution: &'static str,
    pub settings_s: &'static str,
    pub settings_save_failed: &'static str,
    pub settings_save_home_rejected: &'static str,
    pub settings_saved: &'static str,
    pub settings_saved_2: &'static str,
    pub settings_saved_for_all: &'static str,
    pub settings_saved_for_all_cameras: &'static str,
    pub settings_saved_gets_it_when_its: &'static str,
    pub settings_saved_older_video_is_being: &'static str,
    pub settings_saving: &'static str,
    pub settings_saving_for_all: &'static str,
    pub settings_say_what_moves: &'static str,
    pub settings_say_what_moves_2: &'static str,
    pub settings_settings: &'static str,
    pub settings_size_gb: &'static str,
    pub settings_something_went_wrong_try_again: &'static str,
    pub settings_space_low_heading: &'static str,
    pub settings_space_on_each_camera: &'static str,
    pub settings_start_before: &'static str,
    pub settings_storage_duration: &'static str,
    pub settings_that_name_is_too_long: &'static str,
    pub settings_that_wasnt_saved: &'static str,
    pub settings_the_connection_was_lost_try: &'static str,
    pub settings_the_home_computer_is_offline: &'static str,
    pub settings_the_home_computer_is_offline_2: &'static str,
    pub settings_the_picture: &'static str,
    pub settings_this_account_cant_do_that: &'static str,
    pub settings_this_account_is_paused_so: &'static str,
    pub settings_this_cameras_videos: &'static str,
    pub settings_this_deletes_all_video_kept: &'static str,
    pub settings_this_wasnt_kept_try_again: &'static str,
    pub settings_this_wasnt_saved: &'static str,
    pub settings_this_wasnt_saved_the_connection: &'static str,
    pub settings_title: &'static str,
    pub settings_to_have_it_back_start: &'static str,
    pub settings_too_many_wrong_tries_wait: &'static str,
    pub settings_turn_off: &'static str,
    pub settings_turns_with_the_camera: &'static str,
    pub settings_undo: &'static str,
    pub settings_until_space_runs_low: &'static str,
    pub settings_use_for_all_cameras: &'static str,
    pub settings_use_for_both_cameras: &'static str,
    pub settings_videos_have_to_be_kept: &'static str,
    pub settings_volume_percent: &'static str,
    pub settings_was_removed: &'static str,
    pub settings_when_space_runs_low_the: &'static str,
    pub settings_where_theyre_kept: &'static str,
    pub settings_where_videos_are_kept: &'static str,
    pub settings_with_all_its_videos_its: &'static str,
    pub settings_your_login_ended_log_in: &'static str,
    pub settings_your_plan_ended_so_settings: &'static str,
    pub settings_your_voice_there: &'static str,
    pub settings_your_voice_there_2: &'static str,

    // Account settings
    pub account_12_hour_clock: &'static str,
    pub account_12_hour_clock_off: &'static str,
    pub account_12_hour_clock_on: &'static str,
    pub account_change_password: &'static str,
    pub account_changing: &'static str,
    pub account_couldnt_log_out_try_again: &'static str,
    pub account_delete_my_account: &'static str,
    pub account_deleting: &'static str,
    pub account_download_my_data: &'static str,
    pub account_downloading: &'static str,
    pub account_erase: &'static str,
    pub account_erase_with_plan: &'static str,
    pub account_every_other_device_is_logged: &'static str,
    pub account_every_other_device_is_logged_2: &'static str,
    pub account_for_this_account_and_for: &'static str,
    pub account_log_out: &'static str,
    pub account_log_out_other_devices: &'static str,
    pub account_logging_out: &'static str,
    pub account_new_password: &'static str,
    pub account_no_other_device_was_logged: &'static str,
    pub account_of: &'static str,
    pub account_of_the_owners_things_on: &'static str,
    pub account_of_this_device: &'static str,
    pub account_owner: &'static str,
    pub account_password_changed: &'static str,
    pub account_password_changed_2: &'static str,
    pub account_password_now: &'static str,
    pub account_phones_and_browsers_where_this: &'static str,
    pub account_privacy_policy: &'static str,
    pub account_show_passwords: &'static str,
    pub account_space: &'static str,
    pub account_terms: &'static str,
    pub account_that_isnt_the_password_you: &'static str,
    pub account_times_show_as_14_05: &'static str,
    pub account_times_show_as_2_05: &'static str,
    pub account_type_the_password_you_use: &'static str,
    pub account_use_10_characters_or_more: &'static str,
    pub account_used: &'static str,
    pub account_watched_from_outside_this_month: &'static str,
    pub account_with_every_camera_and_video: &'static str,
    pub account_your_account_plan_usage_and: &'static str,
    pub account_your_homes_videos_and_account: &'static str,

    // Home computers
    pub computer_compare_code: &'static str,
    pub computer_copy_up_to_date: &'static str,
    pub computer_copying_to_go: &'static str,
    pub computer_free: &'static str,
    pub computer_home_computers: &'static str,
    pub computer_in_charge_while_the_main: &'static str,
    pub computer_is_one_of_the_homes: &'static str,
    pub computer_is_the_main_computer_now: &'static str,
    pub computer_it_does_everything_whenever_its: &'static str,
    pub computer_it_keeps_a_copy_of: &'static str,
    pub computer_let_it_in: &'static str,
    pub computer_main_computer: &'static str,
    pub computer_main_computer_not_in_charge: &'static str,
    pub computer_make_it_the_main_computer: &'static str,
    pub computer_no: &'static str,
    pub computer_not_connected_try_again_in: &'static str,
    pub computer_offline: &'static str,
    pub computer_spare: &'static str,
    pub computer_status: &'static str,
    pub computer_take_it_out: &'static str,
    pub computer_taken_out_it_keeps_the: &'static str,
    pub computer_that_didnt_work: &'static str,
    pub computer_turned_away: &'static str,
    pub computer_wants_to_join_as_another: &'static str,
    pub computer_was_taken_out: &'static str,

    // Adding a camera
    pub pair_add_a_wi_fi_camera: &'static str,
    pub pair_add_another: &'static str,
    pub pair_add_to_home: &'static str,
    pub pair_added_try: &'static str,
    pub pair_an_old_phone_or_laptop: &'static str,
    pub pair_done: &'static str,
    pub pair_found_address: &'static str,
    pub pair_found_home: &'static str,
    pub pair_give_it_a_name_and: &'static str,
    pub pair_is_in: &'static str,
    pub pair_it_works_for_one_phone: &'static str,
    pub pair_it_works_its_first_video: &'static str,
    pub pair_laptop: &'static str,
    pub pair_leave: &'static str,
    pub pair_leave_what_you_typed_is: &'static str,
    pub pair_leaving: &'static str,
    pub pair_make_your_first_camera: &'static str,
    pub pair_making_the_code: &'static str,
    pub pair_no_answer: &'static str,
    pub pair_no_cameras: &'static str,
    pub pair_no_cameras_here_yet: &'static str,
    pub pair_no_cameras_yet: &'static str,
    pub pair_on_the_old_phone_install: &'static str,
    pub pair_on_the_old_phone_on: &'static str,
    pub pair_open_it_tap_i_have: &'static str,
    pub pair_point_it_at_this_code: &'static str,
    pub pair_stay: &'static str,
    pub pair_the_code_didnt_come: &'static str,
    pub pair_the_code_for_the_old: &'static str,
    pub pair_this_account_cant_add_any: &'static str,
    pub pair_this_account_cant_add_cameras: &'static str,
    pub pair_use_this_device_instead: &'static str,
    pub pair_waiting_for_it: &'static str,

    // Wi-Fi camera setup
    pub wifi_add_camera: &'static str,
    pub wifi_add_cameras: &'static str,
    pub wifi_added: &'static str,
    pub wifi_added_already: &'static str,
    pub wifi_adding: &'static str,
    pub wifi_at_the_home_computer_records: &'static str,
    pub wifi_back: &'static str,
    pub wifi_camera: &'static str,
    pub wifi_camera_address: &'static str,
    pub wifi_camera_name: &'static str,
    pub wifi_change_its_login: &'static str,
    pub wifi_checking: &'static str,
    pub wifi_connect: &'static str,
    pub wifi_connecting: &'static str,
    pub wifi_couldnt_add: &'static str,
    pub wifi_couldnt_connect: &'static str,
    pub wifi_couldnt_look_for_them: &'static str,
    pub wifi_couldnt_save: &'static str,
    pub wifi_done: &'static str,
    pub wifi_error: &'static str,
    pub wifi_give_the_camera_a_name: &'static str,
    pub wifi_its_own_app_shows_it: &'static str,
    pub wifi_look_again: &'static str,
    pub wifi_looking_for_cameras_on_your: &'static str,
    pub wifi_next: &'static str,
    pub wifi_no_camera_answered_some_dont: &'static str,
    pub wifi_nothing_answers_at_this_address: &'static str,
    pub wifi_record_it: &'static str,
    pub wifi_saved: &'static str,
    pub wifi_show_password: &'static str,
    pub wifi_the_camera_answers_but_gives: &'static str,
    pub wifi_the_camera_refused_this_account: &'static str,
    pub wifi_the_cameras_own_not_your: &'static str,
    pub wifi_the_home_computer_records_it: &'static str,
    pub wifi_the_home_computer_records_them: &'static str,
    pub wifi_this_is_what_it_sees: &'static str,
    pub wifi_type_the_cameras_address: &'static str,
    pub wifi_account_name: &'static str,
    pub wifi_what_the_camera_sees_now: &'static str,
    pub wifi_where_it_is_like_front: &'static str,
    pub wifi_which_ones_to_record: &'static str,
    pub wifi_wi_fi_camera: &'static str,
    pub wifi_wi_fi_cameras_at_home: &'static str,

    // Camera places
    pub place_another_place: &'static str,
    pub place_another_place_2: &'static str,
    pub place_beach_house: &'static str,
    pub place_in_its_videos_move_with: &'static str,
    pub place_is_in_now: &'static str,
    pub place_is_it_in_another_place: &'static str,
    pub place_is_on_another_wi_fi: &'static str,
    pub place_its_on_the_same_wi: &'static str,
    pub place_no_same_place: &'static str,
    pub place_saving: &'static str,
    pub place_stays_here: &'static str,
    pub place_this_camera_is_in: &'static str,
    pub place_type_a_name_for_the: &'static str,
    pub place_what_do_you_call_that: &'static str,
    pub place_where_is: &'static str,
    pub place_yes_another_place: &'static str,
    pub place_yes_in: &'static str,

    // Camera page
    pub camera_add_it_again: &'static str,
    pub camera_add_your_first_camera_from: &'static str,
    pub camera_allow_the_camera_for_this: &'static str,
    pub camera_another_app_is_using_it: &'static str,
    pub camera_anyone_on_this_wi_fi: &'static str,
    pub camera_battery: &'static str,
    pub camera_battery_charging: &'static str,
    pub camera_bedroom: &'static str,
    pub camera_browsers_allow_the_camera_only: &'static str,
    pub camera_camera_off: &'static str,
    pub camera_camera_on: &'static str,
    pub camera_cant_reach_trying_again: &'static str,
    pub camera_cant_use_the_camera: &'static str,
    pub camera_charging: &'static str,
    pub camera_connecting: &'static str,
    pub camera_couldnt_start_the_camera_try: &'static str,
    pub camera_details: &'static str,
    pub camera_details_2: &'static str,
    pub camera_disk_full: &'static str,
    pub camera_disk_full_offline: &'static str,
    pub camera_elsewhere: &'static str,
    pub camera_front_door: &'static str,
    pub camera_garden: &'static str,
    pub camera_give_this_camera_a_name: &'static str,
    pub camera_home: &'static str,
    pub camera_hot: &'static str,
    pub camera_href_home: &'static str,
    pub camera_if_you_chose_allow_try: &'static str,
    pub camera_if_your_browser_asks_to: &'static str,
    pub camera_it_can_start_once_the: &'static str,
    pub camera_it_cant_reach_it_keeps: &'static str,
    pub camera_it_cant_save_videos_on: &'static str,
    pub camera_it_gets_your_home_ready: &'static str,
    pub camera_it_runs_on_its_battery: &'static str,
    pub camera_it_was_started_again_somewhere: &'static str,
    pub camera_keep_this_page_open_and: &'static str,
    pub camera_keeps_low: &'static str,
    pub camera_keeps_minute: &'static str,
    pub camera_keeps_minutes_one: &'static str,
    pub camera_keeps_minutes_other: &'static str,
    pub camera_keeps_motion: &'static str,
    pub camera_keeps_seconds_one: &'static str,
    pub camera_keeps_seconds_other: &'static str,
    pub camera_kitchen: &'static str,
    pub camera_let_it_speak: &'static str,
    pub camera_living_room: &'static str,
    pub camera_load_it_again: &'static str,
    pub camera_log_in_and_add_it: &'static str,
    pub camera_log_in_first_so_that: &'static str,
    pub camera_looking_for_your_home: &'static str,
    pub camera_low_battery: &'static str,
    pub camera_lower_quality_to_save_power: &'static str,
    pub camera_name: &'static str,
    pub camera_names_to_tap: &'static str,
    pub camera_no_account_at_home_on: &'static str,
    pub camera_no_camera_found: &'static str,
    pub camera_not_in_any_more_nobody: &'static str,
    pub camera_not_in_nobody_sees_its: &'static str,
    pub camera_not_known_yet: &'static str,
    pub camera_not_recording: &'static str,
    pub camera_nothing: &'static str,
    pub camera_on: &'static str,
    pub camera_on_battery: &'static str,
    pub camera_on_this_device_on_the: &'static str,
    pub camera_one_step_left_on_your: &'static str,
    pub camera_only_people_with_the_password: &'static str,
    pub camera_open_the_secure_address: &'static str,
    pub camera_opening_the_camera: &'static str,
    pub camera_people_here_will_be_filmed: &'static str,
    pub camera_picture: &'static str,
    pub camera_plug_it_in_and_keep: &'static str,
    pub camera_power: &'static str,
    pub camera_power_hot: &'static str,
    pub camera_power_saver: &'static str,
    pub camera_preview_error: &'static str,
    pub camera_queue_mb: &'static str,
    pub camera_record_for_one_of_yours: &'static str,
    pub camera_recording: &'static str,
    pub camera_refused_by: &'static str,
    pub camera_refused_cloud: &'static str,
    pub camera_refused_home: &'static str,
    pub camera_removed: &'static str,
    pub camera_sending_to: &'static str,
    pub camera_someone_is_speaking_to_you: &'static str,
    pub camera_someone_is_watching_live: &'static str,
    pub camera_someone_spoke_to_you_but: &'static str,
    pub camera_something_is_moving: &'static str,
    pub camera_start_camera: &'static str,
    pub camera_starting: &'static str,
    pub camera_stop_camera: &'static str,
    pub camera_switch_to_back_camera: &'static str,
    pub camera_switch_to_front_camera: &'static str,
    pub camera_that_home_isnt_in_this: &'static str,
    pub camera_the_camera_gave_no_video: &'static str,
    pub camera_the_camera_hasnt_opened: &'static str,
    pub camera_the_camera_is_busy: &'static str,
    pub camera_the_camera_was_unplugged_or: &'static str,
    pub camera_the_cloud: &'static str,
    pub camera_the_home: &'static str,
    pub camera_the_home_computer: &'static str,
    pub camera_this_address_cant_use_the: &'static str,
    pub camera_this_browser_already_runs_a: &'static str,
    pub camera_this_browser_couldnt_make_the: &'static str,
    pub camera_this_device_has_no_camera: &'static str,
    pub camera_this_device_is_full_make: &'static str,
    pub camera_this_device_is_hot_so: &'static str,
    pub camera_this_device_isnt_on_the: &'static str,
    pub camera_this_home_has_none_yet: &'static str,
    pub camera_this_page_cant_find_your: &'static str,
    pub camera_this_page_is_out_of: &'static str,
    pub camera_use_at_most_60_characters: &'static str,
    pub camera_videos_since_it_started: &'static str,
    pub camera_waiting_to_be_added: &'static str,
    pub camera_waiting_to_be_sent: &'static str,
    pub camera_what_the_camera_does: &'static str,
    pub camera_what_the_camera_sees: &'static str,
    pub camera_where_is_this_device: &'static str,
    pub camera_where_it_orientation_everyone_who: &'static str,
    pub camera_you_stopped_it_nothing_is: &'static str,
    pub camera_your_home: &'static str,

    // Camera engine
    pub camera_no_2d_context: &'static str,
    pub camera_resolution_error: &'static str,
    pub camera_the_browser_dropped_the_camera: &'static str,
    pub camera_stopped_no_video: &'static str,
    pub camera_stopped_in_another_tab: &'static str,
    pub camera_this_device_couldnt_prove_it: &'static str,

    // Talking and sound settings
    pub sound_its_browser_couldnt_play_it: &'static str,
    pub sound_its_page_needs_a_tap: &'static str,
    pub talk_0: &'static str,
    pub talk_already_playing: &'static str,
    pub talk_browsers_allow_the_microphone_only: &'static str,
    pub talk_canceled: &'static str,
    pub talk_couldnt_record_it_try_again: &'static str,
    pub talk_hold_to_talk: &'static str,
    pub talk_is_playing_it: &'static str,
    pub talk_it_wasnt_played: &'static str,
    pub talk_let_go_to_send: &'static str,
    pub talk_loud: &'static str,
    pub talk_mic_error: &'static str,
    pub talk_no_answer_came: &'static str,
    pub talk_normal: &'static str,
    pub talk_not_connected_try_again_when: &'static str,
    pub talk_opening_the_microphone: &'static str,
    pub talk_play_a_test_sound: &'static str,
    pub talk_played_did_you_hear_three: &'static str,
    pub talk_played_on: &'static str,
    pub talk_playing: &'static str,
    pub talk_plays_it_on_its_speaker: &'static str,
    pub talk_quiet: &'static str,
    pub talk_sending: &'static str,
    pub talk_speak_now: &'static str,
    pub talk_tap_to_send: &'static str,
    pub talk_that_was_too_short_hold: &'static str,
    pub talk_the_android_app_sets_the: &'static str,
    pub talk_the_microphone_didnt_start_try: &'static str,
    pub talk_this_device_has_no_microphone: &'static str,
    pub talk_volume: &'static str,
    pub talk_volume_percent: &'static str,
    pub talk_while_you_watch_live_hold: &'static str,
    pub talk_your_browser_blocks_the_microphone: &'static str,
    pub talk_your_voice: &'static str,

    // Login
    pub login_1_more_wrong_try_and: &'static str,
    pub login_2_more_wrong_tries_and: &'static str,
    pub login_at_home_on_the_home: &'static str,
    pub login_cant_connect_right_now_check: &'static str,
    pub login_caps_lock_is_on: &'static str,
    pub login_check_it_and_try_again: &'static str,
    pub login_code: &'static str,
    pub login_code_prompt: &'static str,
    pub login_couldnt_reach_the_home_computer: &'static str,
    pub login_forgot_the_password: &'static str,
    pub login_from_now_on_each_wrong: &'static str,
    pub login_hide: &'static str,
    pub login_logging_in: &'static str,
    pub login_no_owner_password_yet: &'static str,
    pub login_owner_password: &'static str,
    pub login_set_it_now: &'static str,
    pub login_set_owner_here: &'static str,
    pub login_show: &'static str,
    pub login_something_went_wrong_on_the: &'static str,
    pub login_something_went_wrong_try_again: &'static str,
    pub login_that_code_didnt_work_codes: &'static str,
    pub login_that_password_didnt_work: &'static str,
    pub login_the_owner_adds_cameras_and: &'static str,
    pub login_to_open_this_cameras_settings: &'static str,
    pub login_to_open_your_settings: &'static str,
    pub login_to_see: &'static str,
    pub login_to_see_this_camera: &'static str,
    pub login_to_see_this_camera_2: &'static str,
    pub login_to_see_this_video: &'static str,
    pub login_to_see_your_cameras: &'static str,
    pub login_too_many_wrong_tries_you: &'static str,
    pub login_type_the_6_digit_code: &'static str,
    pub login_type_the_password: &'static str,
    pub login_until_its_set_anyone_on: &'static str,
    pub login_use_another_password: &'static str,
    pub login_wait_minutes: &'static str,
    pub login_wait_seconds: &'static str,
    pub login_you_can_try_again_now: &'static str,
    pub login_you_stay_logged_in_to: &'static str,

    // Accounts and passkeys (the cloud)
    pub account_use_at_most: &'static str,
    pub auth_add_password: &'static str,
    pub auth_choose_new_password: &'static str,
    pub auth_choose_password: &'static str,
    pub auth_email: &'static str,
    pub auth_email_invalid: &'static str,
    pub auth_email_needed: &'static str,
    pub auth_email_unavailable: &'static str,
    pub auth_log_in_again_to_add: &'static str,
    pub auth_password_added: &'static str,
    pub auth_password_hint: &'static str,
    pub auth_password_too_long: &'static str,
    pub auth_reset_expired: &'static str,
    pub auth_reset_log_in_with_code: &'static str,
    pub auth_reset_sent: &'static str,
    pub auth_send_link: &'static str,
    pub auth_send_new_link: &'static str,
    pub auth_send_temporary: &'static str,
    pub auth_sending: &'static str,
    pub auth_signup: &'static str,
    pub auth_signup_sent: &'static str,
    pub auth_suspended: &'static str,
    pub auth_temporary_once: &'static str,
    pub auth_title_choose_password: &'static str,
    pub passkey_add: &'static str,
    pub passkey_add_failed: &'static str,
    pub passkey_added: &'static str,
    pub passkey_added_on: &'static str,
    pub auth_adding: &'static str,
    pub passkey_default_name: &'static str,
    pub passkey_device_name: &'static str,
    pub passkey_exists: &'static str,
    pub passkey_intro: &'static str,
    pub passkey_list_failed: &'static str,
    pub passkey_log_in_again_to_add: &'static str,
    pub passkey_log_in_again_to_remove: &'static str,
    pub passkey_login: &'static str,
    pub passkey_login_failed: &'static str,
    pub passkey_never_used: &'static str,
    pub passkey_only_way: &'static str,
    pub passkey_remove_failed: &'static str,
    pub passkey_remove_question: &'static str,
    pub passkey_removed: &'static str,
    pub passkey_unknown: &'static str,
    pub passkey_used_on: &'static str,
    pub passkeys: &'static str,

    // Dates, times and units
    pub date_at_time: &'static str,
    pub date_long: &'static str,
    pub date_long_year: &'static str,
    pub date_month_day: &'static str,
    pub date_short: &'static str,
    pub date_short_year: &'static str,
    pub date_today: &'static str,
    pub date_today_inline: &'static str,
    pub date_yesterday: &'static str,
    pub date_yesterday_inline: &'static str,
    pub decimal_sep: &'static str,
    pub duration_pair: &'static str,
    pub hours_one: &'static str,
    pub hours_other: &'static str,
    pub hours_short: &'static str,
    pub hours_zero: &'static str,
    pub minutes_one: &'static str,
    pub minutes_other: &'static str,
    pub minutes_short: &'static str,
    pub minutes_zero: &'static str,
    pub months_long: [&'static str; 12],
    pub months_short: [&'static str; 12],
    pub seconds_one: &'static str,
    pub seconds_other: &'static str,
    pub seconds_short: &'static str,
    pub seconds_zero: &'static str,
    pub size_gb: &'static str,
    pub thousands_sep: &'static str,
    pub time_hours_ago: &'static str,
    pub time_just_now: &'static str,
    pub time_minutes_ago: &'static str,
    pub weekdays_long: [&'static str; 7],
    pub weekdays_short: [&'static str; 7],

    // Connection and media errors
    pub client_refused: &'static str,
    pub client_the_piece_did_not_arrive: &'static str,
    pub client_the_store_did_not_answer: &'static str,
    pub error_connection_lost: &'static str,
    pub error_home_offline: &'static str,
    pub error_owner_ended: &'static str,
    pub error_sentence: &'static str,
    pub key_indexeddb_request_failed: &'static str,
    pub key_this_browser_has_no_indexeddb: &'static str,
    pub net_the_server_refused_the_connection: &'static str,
    pub player_context_error: &'static str,
    pub player_no_addsourcebuffer: &'static str,
    pub player_no_room_for_more_video: &'static str,
    pub player_this_browser_cannot_play_video: &'static str,
    pub util_http: &'static str,
    pub util_this_browser_cannot_share_files: &'static str,
    pub util_unexpected_value: &'static str,

    // Shared controls and lists
    pub add_camera: &'static str,
    pub and: &'static str,
    pub cameras: &'static str,
    pub cancel: &'static str,
    pub close: &'static str,
    pub delete: &'static str,
    pub keep_it: &'static str,
    pub list_and: &'static str,
    pub list_separator: &'static str,
    pub log_in: &'static str,
    pub logged_in: &'static str,
    pub middle_dot: &'static str,
    pub ok: &'static str,
    pub parts_back_to: &'static str,
    pub parts_old_phone_home_camera_to: &'static str,
    pub password: &'static str,
    pub save: &'static str,
    pub sentences: &'static str,
    pub try_again: &'static str,
    pub use_as_camera: &'static str,
    pub your_cameras: &'static str,
}

use std::fmt::{Display, Write};

use crate::util;

const LANG_KEY: &str = "homecam.lang";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Es,
    Pt,
    De,
    Fr,
}

impl Lang {
    pub const ALL: [Self; 5] = [Self::En, Self::Es, Self::Pt, Self::De, Self::Fr];

    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
            Self::Pt => "pt-BR",
            Self::De => "de",
            Self::Fr => "fr",
        }
    }

    pub const fn android_code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
            Self::Pt => "pt",
            Self::De => "de",
            Self::Fr => "fr",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Es => "Español",
            Self::Pt => "Português",
            Self::De => "Deutsch",
            Self::Fr => "Français",
        }
    }

    pub const fn one(self, n: i64) -> bool {
        n == 1 || matches!(self, Self::Fr) && n == 0
    }

    const fn words(self) -> &'static Words {
        match self {
            Self::En => &en::EN,
            Self::Es => &es::ES,
            Self::Pt => &pt::PT,
            Self::De => &de::DE,
            Self::Fr => &fr::FR,
        }
    }
}

fn match_tag(tag: &str) -> Option<Lang> {
    let primary = tag.trim().split(['-', '_']).next()?;
    if primary.is_empty() {
        return None;
    }
    Lang::ALL.into_iter().find(|lang| lang.android_code().eq_ignore_ascii_case(primary))
}

fn preferred_language(saved: Option<&str>, browser: impl IntoIterator<Item = impl AsRef<str>>) -> Lang {
    saved_language(saved).or_else(|| browser.into_iter().find_map(|tag| match_tag(tag.as_ref()))).unwrap_or(Lang::En)
}

fn saved_language(saved: Option<&str>) -> Option<Lang> {
    saved?.split(',').find_map(match_tag)
}

thread_local! {
    static SAVED: Option<Lang> = if cfg!(target_arch = "wasm32") {
        match util::android_app_language() {
            Some(tags) => saved_language((!tags.trim().is_empty()).then_some(tags.as_str())),
            None => saved_language(util::local_get(LANG_KEY).as_deref()),
        }
    } else {
        None
    };
    static CURRENT: Lang = saved().unwrap_or_else(|| {
        if cfg!(target_arch = "wasm32") {
            if let Some(tags) = util::android_system_language().filter(|t| !t.trim().is_empty()) {
                return preferred_language(None, tags.split(','));
            }
            preferred_language(None, util::window().navigator().languages().iter().filter_map(|tag| tag.as_string()))
        } else {
            Lang::En
        }
    });
}

pub fn saved() -> Option<Lang> {
    SAVED.with(|saved| *saved)
}

pub fn lang() -> Lang {
    CURRENT.with(|lang| *lang)
}

pub fn w() -> &'static Words {
    lang().words()
}

pub fn init() {
    let lang = lang();
    if let Some(root) = util::window().document().and_then(|doc| doc.document_element()) {
        let _ = root.set_attribute("lang", lang.code());
    }
}

pub fn choose(choice: Option<Lang>) -> bool {
    let window = util::window();
    let stored = window.local_storage().ok().flatten().is_some_and(|storage| {
        match choice {
            Some(lang) => storage.set_item(LANG_KEY, lang.code()),
            None => storage.remove_item(LANG_KEY),
        }
        .is_ok()
    });
    if util::android_set_language(choice.map(Lang::android_code)) {
        return true;
    }
    stored && window.location().reload().is_ok()
}

/// Format a whole number with the active language's thousands separator.
pub fn whole(n: u64) -> String {
    whole_with(n, w().thousands_sep)
}

fn whole_with(n: u64, sep: &str) -> String {
    let s = n.to_string();
    if s.len() <= 3 || sep.is_empty() {
        return s;
    }
    let mut out = String::with_capacity(s.len() + (s.len() - 1) / 3 * sep.len());
    let first = s.len() % 3;
    let mut idx = if first == 0 { 3 } else { first };
    out.push_str(&s[..idx]);
    while idx < s.len() {
        out.push_str(sep);
        out.push_str(&s[idx..idx + 3]);
        idx += 3;
    }
    out
}

/// Substitute placeholders in one pass. Values are inserted verbatim, including any braces.
pub fn fill(template: &str, values: &[(&str, &dyn Display)]) -> String {
    let mut result = String::with_capacity(template.len());
    for (text, key) in segments(template) {
        result.push_str(text);
        if let Some(key) = key {
            if let Some((_, value)) = values.iter().find(|(name, _)| *name == key) {
                let _ = write!(result, "{value}");
            } else {
                result.push('{');
                result.push_str(key);
                result.push('}');
            }
        }
    }
    result
}

fn segments(mut template: &str) -> impl Iterator<Item = (&str, Option<&str>)> {
    std::iter::from_fn(move || {
        if template.is_empty() {
            return None;
        }
        if let Some((text, rest)) = template.split_once('{')
            && let Some((key, rest)) = rest.split_once('}')
        {
            template = rest;
            return Some((text, Some(key)));
        }
        Some((std::mem::take(&mut template), None))
    })
}

/// Render translated sentences that contain a link, a name, or another inline element.
pub fn rich(template: &str, mut value: impl FnMut(&str) -> Option<leptos::prelude::AnyView>) -> Vec<leptos::prelude::AnyView> {
    use leptos::prelude::IntoAny;

    let mut views = Vec::new();
    for (text, key) in segments(template) {
        if !text.is_empty() {
            views.push(text.to_string().into_any());
        }
        if let Some(key) = key {
            views.push(value(key).unwrap_or_else(|| format!("{{{key}}}").into_any()));
        }
    }
    views
}

#[cfg(test)]
mod tests {
    use super::{Lang, fill, preferred_language, whole_with};

    #[test]
    fn saved_choice_wins_and_browser_preferences_keep_their_order() {
        assert_eq!(preferred_language(Some("pt-BR"), ["de-DE", "fr"]), Lang::Pt);
        assert_eq!(preferred_language(Some("pt"), ["de-DE", "fr"]), Lang::Pt);
        assert_eq!(preferred_language(Some("pt-PT"), ["de-DE", "fr"]), Lang::Pt);
        assert_eq!(preferred_language(Some("es,en"), ["de-DE"]), Lang::Es);
        assert_eq!(preferred_language(Some("ja"), ["it-IT", "ES-mx", "de"]), Lang::Es);
        assert_eq!(preferred_language(None, ["pt-PT", "en"]), Lang::Pt);
        assert_eq!(preferred_language(None, ["ja", "it"]), Lang::En);
    }

    #[test]
    fn plural_rules_allow_zero_only_in_french() {
        for lang in Lang::ALL {
            assert!(lang.one(1));
            assert!(!lang.one(2));
            assert_eq!(lang.one(0), lang == Lang::Fr);
        }
    }

    #[test]
    fn placeholders_can_be_reordered_repeated_and_contain_braces() {
        assert_eq!(fill("{time} · {name}, {n} / {n}", &[("name", &"Entrée {n}"), ("n", &7), ("time", &"13:24")]), "13:24 · Entrée {n}, 7 / 7");
    }

    #[test]
    fn whole_numbers_use_each_languages_thousands_separator() {
        assert_eq!(whole_with(999, Lang::En.words().thousands_sep), "999");
        assert_eq!(whole_with(1234, Lang::En.words().thousands_sep), "1,234");
        assert_eq!(whole_with(1_234_567, Lang::Es.words().thousands_sep), "1.234.567");
        assert_eq!(whole_with(1_234_567, Lang::Pt.words().thousands_sep), "1.234.567");
        assert_eq!(whole_with(1_234_567, Lang::De.words().thousands_sep), "1.234.567");
        assert_eq!(whole_with(1_234_567, Lang::Fr.words().thousands_sep), "1\u{202f}234\u{202f}567");
    }

    #[test]
    fn all_five_languages_have_localized_tables_and_calendars() {
        let en = Lang::En.words();
        for lang in Lang::ALL {
            let w = lang.words();
            assert!(!w.decimal_sep.is_empty());
            assert!(!w.thousands_sep.is_empty());
            assert_eq!(w.months_long.len(), 12);
            assert_eq!(w.months_short.len(), 12);
            assert_eq!(w.weekdays_long.len(), 7);
            assert_eq!(w.weekdays_short.len(), 7);
            if lang != Lang::En {
                assert_ne!(w.start_turn_an_old_phone_into, en.start_turn_an_old_phone_into);
                assert_ne!(w.health_things_to_check, en.health_things_to_check);
                assert_ne!(w.login_owner_password, en.login_owner_password);
                assert_ne!(w.weekdays_long[0], en.weekdays_long[0]);
                assert_ne!(w.months_long[0], en.months_long[0]);
            }
        }
    }
}
