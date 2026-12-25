//! A note over the menu that waits for an answer: one thing worth saying, such as where the report about a crash lies.
use crate::draw::*;
use crate::{Cx, Ui};

#[derive(Clone, PartialEq, Debug)]
pub struct Note { pub title: String, pub text: String, /// shown on a line of its own, and offered to be opened in the Finder
    pub file: String }
impl Note {
    pub fn after_crash(file: &str) -> Note {
        Note { title: "SORRY, THE GAME STOPPED LAST TIME".into(), text: "A report about it lies on this Mac. Nothing was sent. If you like, pass it on to whoever gave you the game: it helps to find the fault.".into(), file: file.into() }
    }
    /// Nothing the player changes will be there next time.
    pub fn not_saved(disk_full: bool) -> Note {
        let why = if disk_full { "This Mac's disk is full." } else { "macOS does not let the game write its files." };
        let then = if disk_full { "Make some room, then start the game again." } else { "Restarting the Mac may help." };
        Note { title: "YOUR SETTINGS CANNOT BE SAVED".into(), text: format!("{why} You can play, but settings and progress from now on are gone when you quit. {then}"), file: String::new() }
    }
}
const OK_ID: u32 = 9_700;
const SHOW_ID: u32 = 9_701;

impl Ui {
    pub(crate) fn menu_note(&mut self, cx: &mut Cx) {
        let Some(note) = self.note.clone() else { return };
        cx.p.rect(r(0.0, 0.0, cx.w, cx.hh), 0.0, fade(pal::DEEP, 0.55));
        let w = 600.0f32.min(cx.w - 40.0);
        let panel = r((cx.w - w) * 0.5, cx.hh * 0.5 - 125.0, w, 250.0);
        // twice: nothing shines through
        for _ in 0..2 { cx.p.panel(panel, 24.0, Cut::Tr, 1.2) }
        let (x, room) = (panel.x + 30.0, panel.w - 60.0);
        cx.p.textc(T::disp(25.0), x, panel.y + 42.0, &note.title);
        cx.p.wrap(T::ui(16.0).col(pal::TEXT), x, panel.y + 80.0, room, 22.0, &note.text);
        let small = T::ui(13.5).col(pal::DIM);
        cx.p.textc(small, x, panel.y + 146.0, &shorter(&note.file, |s| cx.p.tw(small, s) <= room));
        self.primary = OK_ID;
        let button = r(x, panel.b() - 70.0, 200.0, 44.0);
        if self.opt_button(cx, OK_ID, button, "OK", true) { self.note = None }
        if !note.file.is_empty() && self.opt_button(cx, SHOW_ID, button.mv(214.0, 0.0), "Show the report", false) { self.show_file = Some(note.file); self.note = None }
    }
}
/// The end of a path tells more than its beginning.
fn shorter(path: &str, fits: impl Fn(&str) -> bool) -> String {
    if fits(path) { return path.into() }
    let starts: Vec<usize> = path.char_indices().map(|c| c.0).collect();
    starts.into_iter().map(|i| format!("...{}", &path[i..])).find(|s| fits(s)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn a_long_path_keeps_its_end() { assert_eq!(shorter("/a/b", |_| true), "/a/b"); assert_eq!(shorter("/Users/ä/Logs/crash_1.txt", |s| s.chars().count() <= 14), "...crash_1.txt"); assert_eq!(shorter("x", |_| false), "") }
}

impl Ui {
    pub(crate) fn draw_reels(&self,cx:&mut Cx){
        use crate::ReelOverlay::*;
        let x=cx.w/2.;
        match &self.reel{
            Off=>{},
            Hint=>{
                let y=cx.hh-cx.s[3]-20.;
                cx.p.rect(r(x-72.,y-13.,144.,26.),5.,fade(pal::DEEP,0.85));
                cx.p.textc(T::label(16.).col(pal::AMBER).mid(),x,y,"R     REPLAYS");
            }
            Library(rows)=>{
                cx.act.clear();
                let w=540f32.min(cx.w-32.);let y=(cx.hh-356.)/2.;let left=x-w/2.;
                cx.p.rect(r(0.,0.,cx.w,cx.hh),0.,fade(pal::DEEP,0.74));
                cx.p.rect(r(left,y,w,356.),8.,pal::NAVY);
                cx.p.textc(T::disp(33.),left+22.,y+35.,"REPLAYS");
                cx.p.textc(T::ui(15.).col(pal::DIM).right(),left+w-20.,y+36.,"Latest 12 on this Mac");
                if rows.is_empty(){cx.p.textc(T::ui(19.).mid(),x,y+165.,"Play a match to start your collection.");}
                for (i,(selected,label)) in rows.iter().enumerate(){
                    let cy=y+85.+44.*i as f32;
                    cx.p.rect(r(left+15.,cy-19.,w-30.,38.),4.,if *selected{pal::AMBER}else{pal::NAVY2});
                    cx.p.textc(T::ui(18.).col(if *selected{pal::DEEP}else{pal::TEXT}),left+30.,cy,label);
                }
                cx.p.textc(T::label(17.).mid(),x,y+306.,"Up / Down   Select       Enter   Watch       Esc   Back");
                cx.p.textc(T::ui(14.).mid().col(pal::DIM),x,y+331.,"F   Show in Finder to save a copy");
            }
            Player(title)=>{
                cx.act.clear();
                if let Some(t)=title{
                    let y=cx.hh-cx.s[3]-55.;
                    let w=646f32.min(cx.w-20.);
                    cx.p.rect(r(x-w/2.,y-30.,w,70.),6.,fade(pal::DEEP,0.89));
                    cx.p.textc(T::label(21.).col(pal::AMBER).mid(),x,y-10.,t);
                    cx.p.textc(T::ui(15.).mid(),x,y+17.,"Space  Pause     C  Camera     H  Hide     Up / Down  Speed     Left / Right  10s     Esc  Exit");
                }
            }
        }
    }
}
