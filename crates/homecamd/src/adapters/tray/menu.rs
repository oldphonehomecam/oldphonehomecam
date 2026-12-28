//! The sign as the desktop's bar takes it (`StatusNotifierItem`): its icon, words and menu.

use ksni::menu::StandardItem;
use ksni::{Icon, MenuItem, Status, ToolTip, Tray};

use crate::adapters::tray::desktop::{open, systemctl};
use crate::adapters::tray::icon::icon;
use crate::models::sign::{Look, Sign};

impl Tray for Sign {
    fn id(&self) -> String {
        "homecam".into()
    }
    fn title(&self) -> String {
        "homecam".into()
    }
    fn status(&self) -> Status {
        Status::Active
    }
    fn icon_pixmap(&self) -> Vec<Icon> {
        let look = match (self.state.camera, &self.state.home) {
            (Some(true), _) => Look::Recording,
            (_, None) => Look::Down,
            _ => Look::Running,
        };
        [22, 32, 64].map(|s| icon(look, s)).into()
    }
    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: self.headline(),
            description: self.home_line(),
            ..Default::default()
        }
    }
    fn activate(&mut self, _x: i32, _y: i32, _xdg_token: Option<String>) {
        open(&self.page);
    }
    fn menu(&self) -> Vec<MenuItem<Self>> {
        let mut m: Vec<MenuItem<Self>> = vec![StandardItem {
            label: self.headline(),
            enabled: false,
            ..Default::default()
        }
        .into()];
        if let Some(on) = self.state.camera {
            let (label, verb) = if on {
                ("Stop camera", "stop")
            } else {
                ("Start camera", "start")
            };
            m.push(
                StandardItem {
                    label: label.into(),
                    activate: Box::new(move |s: &mut Self, _| {
                        systemctl(verb);
                        s.state.camera = Some(!on);
                    }),
                    ..Default::default()
                }
                .into(),
            );
        }
        m.push(MenuItem::Separator);
        m.push(
            StandardItem {
                label: self.home_line(),
                enabled: false,
                ..Default::default()
            }
            .into(),
        );
        m.push(
            StandardItem {
                label: "Open the home's page".into(),
                enabled: self.state.home.is_some(),
                activate: Box::new(|s: &mut Self, _| open(&s.page)),
                ..Default::default()
            }
            .into(),
        );
        m
    }
}
