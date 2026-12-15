use serde::Deserialize;

#[derive(Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Texts {
    pub save_anyway_title: String,
    pub lines_without_time: String,
    pub lines_out_of_order: String,
    pub save_anyway: String,
    pub cancel: String,
    pub replace_title: String,
    pub replace_message: String,
    pub replace: String,
    pub unsaved_title: String,
    pub unsaved_message: String,
    pub save: String,
    pub dont_save: String,
    pub unsynced_title: String,
    pub unsynced_message: String,
    pub close: String,
    pub lrc_found_title: String,
    pub lrc_found_message: String,
    pub txt_found_title: String,
    pub txt_found_message: String,
    pub open: String,
    pub not_now: String,
    pub audio_files: String,
    pub lyrics_files: String,
}

impl Default for Texts {
    fn default() -> Texts {
        Texts {
            save_anyway_title: "Save anyway?".to_string(),
            lines_without_time: "Lines without a time: {count}. They won't be in the file."
                .to_string(),
            lines_out_of_order: "Lines earlier than the line above them: {count}. Players may show them in the wrong order.".to_string(),
            save_anyway: "Save anyway".to_string(),
            cancel: "Cancel".to_string(),
            replace_title: "Replace the LRC file?".to_string(),
            replace_message: "{name} already exists. Replace it?".to_string(),
            replace: "Replace".to_string(),
            unsaved_title: "Save the LRC file?".to_string(),
            unsaved_message: "The synced lines aren't saved.".to_string(),
            save: "Save".to_string(),
            dont_save: "Don't save".to_string(),
            unsynced_title: "Close without saving?".to_string(),
            unsynced_message: "The lyrics have no times yet, so they can't be saved as LRC. They will be lost when LiSync closes.".to_string(),
            close: "Close".to_string(),
            lrc_found_title: "Synced lyrics found".to_string(),
            lrc_found_message: "{name} is next to the song. Open its lyrics to fix or finish them?"
                .to_string(),
            txt_found_title: "Lyrics found".to_string(),
            txt_found_message: "{name} is next to the song. Open its lyrics to sync them?".to_string(),
            open: "Open".to_string(),
            not_now: "Not now".to_string(),
            audio_files: "Audio".to_string(),
            lyrics_files: "Lyrics".to_string(),
        }
    }
}
