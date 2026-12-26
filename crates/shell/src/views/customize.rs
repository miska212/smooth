//! Full-screen bar customization overlay: drag segments onto the bar, reorder freely, or pull off the bar to hide.
use super::settings::island_name;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::Island;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 28.0;
const CARD_GAP: f32 = 12.0;
const AVAIL_H: f32 = 76.0;
const ACTIVE_H: f32 = 64.0;
const RADIUS: f32 = 16.0;

pub fn size(ctx: Ctx) -> (f32, f32) {
    let w = (ctx.w - 32.0).max(480.0);
    let h = (ctx.h - crate::layout::STRIP - 32.0).max(320.0);
    (w, h)
}

pub fn island_glyph(i: Island) -> char {
    match i {
        Island::Status => g::CLOCK,
        Island::Tray => g::MORE,
        Island::Pill => g::HOME,
        Island::Apps => g::APPS,
        Island::Memory => g::MEMORY,
        Island::Cpu => g::CPU,
        Island::Disk => g::DISK,
        Island::Network => g::NETWORK,
        Island::Ai => g::BOLT,
        Island::Github => g::CODE,
        Island::ScreenTime => g::TIMER,
        Island::Wallpaper => g::PICTURE,
        Island::ShowDesktop => g::SCREEN,
    }
}

fn island_desc(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock, weather, volume, Wi-Fi and quick settings"),
        Island::Tray => tr("Pinned background app icons"),
        Island::Pill => tr("Music, timer, notifications, stash and home panel"),
        Island::Apps => tr("Start button, pinned and open applications"),
        Island::Memory => tr("Live RAM usage ring and top processes"),
        Island::Cpu => tr("Live processor load ring and top processes"),
        Island::Disk => tr("Free disk space or drive activity"),
        Island::Network => tr("Live download and upload speeds"),
        Island::Ai => tr("Usage rings for your AI plans and accounts"),
        Island::Github => tr("Your recent GitHub contribution activity"),
        Island::ScreenTime => tr("Daily screen time summary"),
        Island::Wallpaper => tr("Quick wallpaper switcher"),
        Island::ShowDesktop => tr("One-click button to toggle the desktop"),
    }
}

pub fn draw(ui: &mut Ui) {
    let c = ui.c;
    let mut a = ui.p.area().inset(PAD, 22.0);

    // Header bar
    let mut head = a.cut_top(54.0);
    let done_label = tr("Done");
    let done_w = (ui.p.measure(done_label, 13.0, 600) + 46.0).max(96.0);
    ui.button(head.cut_right(done_w).center(done_w, 36.0), Some(g::CHECK), done_label, Kind::Primary, Act::Close);
    head.cut_right(10.0);

    let reset_label = tr("Reset to default");
    let reset_w = ui.p.measure(reset_label, 13.0, 600) + 46.0;
    ui.button(head.cut_right(reset_w).center(reset_w, 36.0), Some(g::RESTART), reset_label, Kind::Normal, Act::ResetBar);
    head.cut_right(14.0);

    let icon_box = head.cut_left(40.0).center(38.0, 38.0);
    ui.p.fill(icon_box, 12.0, c.accent.alpha(0.16));
    ui.p.icon(g::EDIT, icon_box, 18.0, c.accent);
    head.cut_left(14.0);

    let title_r = head.cut_top(26.0);
    ui.text(tr("Customize bar"), title_r, 21.0, 600, c.text);
    ui.text(tr("Drag segments onto the bar to add them, reorder freely, or pull items up here to hide them."), head, 13.0, 400, c.dim);

    a.cut_top(14.0);

    // Interactive drop zone / status banner
    let banner = a.cut_top(58.0);
    draw_banner(ui, banner);

    a.cut_top(16.0);

    // Measure scrollable body height
    let h = {
        let mut dry = Body { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true };
        layout_body(&mut dry);
        1e5 - dry.a.h
    };
    ui.out.body = Some((a, h + 16.0));
}

fn draw_banner(ui: &mut Ui, r: Rect) {
    let c = ui.c;
    let (bg, fg, icon, text) = if let Some((island, over_remove)) = ui.st.drag_island {
        if island.fixed() {
            (c.card, c.dim, g::APPS, tr("Drag left or right along the bar to reorder {}").replace("{}", island_name(island)))
        } else if over_remove {
            (c.bad.alpha(0.24), c.bad, g::HIDE, tr("Release to hide {} from the bar").replace("{}", island_name(island)))
        } else {
            (c.card, c.text, g::UP, tr("Drag up here to hide {} from the bar").replace("{}", island_name(island)))
        }
    } else if let Some((island, on_bar)) = ui.st.drag_palette {
        if on_bar {
            (c.accent.alpha(0.20), c.accent, g::CHECK, tr("Release to place {} on the bar").replace("{}", island_name(island)))
        } else {
            (c.card, c.text, g::DOWN, tr("Drag down onto the bar to place {}").replace("{}", island_name(island)))
        }
    } else {
        (c.card, c.dim, g::APPS, tr("Drag any segment below onto the bar, or click it to add. Drag any island on the bar to reorder, or pull it up here to hide.").to_string())
    };

    ui.p.fill(r, RADIUS, bg);
    let mut inner = r.inset(18.0, 0.0);
    ui.p.icon(icon, inner.cut_left(22.0), 17.0, fg);
    inner.cut_left(12.0);
    ui.text(&text, inner, 13.5, if ui.st.drag_island.is_some() || ui.st.drag_palette.is_some() { 600 } else { 400 }, fg);
}

pub fn body(ui: &mut Ui) {
    let a = ui.p.area();
    layout_body(&mut Body { ui, a, dry: false });
}

struct Body<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
}

impl Body<'_, '_, '_> {
    fn section(&mut self, title: &str, count: usize) {
        self.a.cut_top(6.0);
        let r = self.a.cut_top(30.0);
        if !self.dry {
            let label = format!("{title} ({count})");
            self.ui.text(&label, r.inset(4.0, 0.0), 13.0, 600, self.ui.c.dim);
        }
        self.a.cut_top(6.0);
    }

    fn grid<T: Copy>(&mut self, items: &[T], card_h: f32, mut paint: impl FnMut(&mut Ui, Rect, T)) {
        let cols = ((self.a.w + CARD_GAP) / 250.0).floor().clamp(2.0, 5.0) as usize;
        for chunk in items.chunks(cols) {
            let row = self.a.cut_top(card_h);
            if !self.dry {
                let cells = row.columns(cols, CARD_GAP);
                for (&item, cell) in chunk.iter().zip(cells) {
                    paint(self.ui, cell, item);
                }
            }
            self.a.cut_top(CARD_GAP);
        }
    }
}

fn layout_body(b: &mut Body) {
    let order = b.ui.st.cfg.bar.order.clone();
    let available: Vec<Island> = Island::ALL.iter().copied().filter(|i| !order.contains(i)).collect();

    b.section(tr("Available segments"), available.len());
    if available.is_empty() {
        let r = b.a.cut_top(48.0);
        if !b.dry {
            let c = b.ui.c;
            b.ui.p.fill(r, RADIUS, c.card);
            b.ui.center(tr("All segments are on the bar. Pull any removable island up from the bar to hide it."), r.inset(16.0, 0.0), 13.0, 400, c.dim);
        }
        b.a.cut_top(16.0);
    } else {
        b.grid(&available, AVAIL_H, |ui, r, island| {
            let c = ui.c;
            let being_dragged = ui.st.drag_palette.is_some_and(|(i, _)| i == island);
            ui.p.fill(r, RADIUS, if being_dragged { c.accent.alpha(0.18) } else { c.card });

            let mut q = r.inset(14.0, 12.0);
            let badge = q.cut_left(40.0).center(40.0, 40.0);
            ui.p.fill(badge, 12.0, c.accent.alpha(0.16));
            ui.p.icon(island_glyph(island), badge, 18.0, c.accent);
            q.cut_left(12.0);

            let plus = q.cut_right(26.0);
            ui.p.icon(g::ADD, plus, 14.0, c.dim);
            q.cut_right(6.0);

            let top = q.cut_top(22.0);
            ui.text(island_name(island), top, 14.0, 600, c.text);
            ui.text(island_desc(island), q, 11.5, 400, c.faint);

            let spot = ui.spot(r, island_name(island), RADIUS, Act::AddIsland(island));
            spot.island = Some(island);
        });
    }

    b.a.cut_top(8.0);
    b.section(tr("On the bar"), order.len());
    b.grid(&order, ACTIVE_H, |ui, r, island| {
        let c = ui.c;
        let held = ui.st.drag_island.is_some_and(|(i, _)| i == island);
        ui.p.fill(r, RADIUS, if held { c.accent.alpha(0.16) } else { c.card });

        let mut q = r.inset(14.0, 10.0);
        let badge = q.cut_left(34.0).center(34.0, 34.0);
        ui.p.fill(badge, 10.0, c.track);
        ui.p.icon(island_glyph(island), badge, 16.0, c.text);
        q.cut_left(12.0);

        if !island.fixed() {
            let btn = q.cut_right(32.0).center(30.0, 30.0);
            ui.icon_button(btn, g::HIDE, tr("Hide from the bar"), Act::HideIsland(island));
            q.cut_right(6.0);
        }

        let top = q.cut_top(20.0);
        ui.text(island_name(island), top, 13.5, 600, c.text);
        let sub = if island.fixed() { tr("Core segment") } else { tr("Drag on bar or pull up to hide") };
        ui.text(sub, q, 11.5, 400, c.faint);
    });
}
