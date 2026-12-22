use crate::{CosmicPanelBackground, CosmicPanelConfig, CosmicPanelOuput, PanelLook};
use cosmic_config::cosmic_config_derive::CosmicConfigEntry;
use cosmic_config::{Config, ConfigGet, ConfigSet, CosmicConfigEntry};
use serde::{Deserialize, Serialize};
use tracing::warn;
use xdg_shell_wrapper_config::{Layer, WrapperConfig, WrapperOutput};

#[derive(Default, Debug, Deserialize, Serialize, Clone, PartialEq, CosmicConfigEntry)]
#[version = 1]
#[serde(deny_unknown_fields)]
pub struct CosmicPanelContainerConfigEntry {
    pub entries: Vec<String>,
}

/// Config structure for the cosmic panel
#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct CosmicPanelContainerConfig {
    pub config_list: Vec<CosmicPanelConfig>,
}

impl WrapperConfig for CosmicPanelContainerConfig {
    fn outputs(&self) -> WrapperOutput {
        self.config_list.iter().fold(WrapperOutput::Name(vec![]), |mut acc, c| {
            let c_output = c.outputs();
            if matches!(acc, WrapperOutput::All) || matches!(c_output, WrapperOutput::All) {
                return WrapperOutput::All;
            } else if let (WrapperOutput::Name(mut new_n), WrapperOutput::Name(acc_vec)) =
                (c_output, &mut acc)
            {
                acc_vec.append(&mut new_n);
            }
            acc
        })
    }

    fn name(&self) -> &str {
        "Cosmic Panel Config"
    }
}

pub const NAME: &str = "fun.wmde.Panel";
pub const VERSION: u64 = 1;

impl CosmicPanelContainerConfig {
    /// load config with the provided name
    pub fn load() -> Result<Self, (Vec<cosmic_config::Error>, Self)> {
        let config = match Self::cosmic_config() {
            Ok(config) => config,
            Err(e) => {
                warn!("Falling back to default panel configuration");
                return Err((vec![e], Self::fallback()));
            },
        };
        Self::load_from_config(&config, false)
    }

    /// WMDE: the shipped layout, for when the user's list of panels cannot be read; the
    /// compiled default only when the system config cannot be read either.
    fn fallback() -> Self {
        Config::system(NAME, VERSION)
            .ok()
            .and_then(|config| Self::load_from_config(&config, true).ok())
            .unwrap_or_default()
    }

    pub fn load_from_config(
        config: &Config,
        system: bool,
    ) -> Result<Self, (Vec<cosmic_config::Error>, Self)> {
        let entry_names = match config.get::<Vec<String>>("entries") {
            Ok(names) => names,
            Err(e) => {
                warn!("Falling back to default panel configuration");
                let fallback = if system { Self::default() } else { Self::fallback() };
                return Err((vec![e], fallback));
            },
        };
        let mut config_list = Vec::new();
        let mut entry_errors = Vec::new();

        for name in entry_names {
            let config = match if system {
                Config::system(format!("{}.{}", NAME, name).as_str(), VERSION)
            } else {
                Config::new(format!("{}.{}", NAME, name).as_str(), VERSION)
            } {
                Ok(config) => config,
                Err(e) => {
                    entry_errors.push(e);
                    continue;
                },
            };
            match CosmicPanelConfig::get_entry(&config) {
                Ok(entry) => {
                    config_list.push(entry);
                },
                Err((mut errors, entry)) => {
                    config_list.push(entry);
                    entry_errors.append(&mut errors);
                },
            };
        }
        if entry_errors.is_empty() {
            Ok(Self { config_list })
        } else {
            Err((entry_errors, Self { config_list }))
        }
    }

    pub fn configs_for_output(&self, output_name: &str) -> Vec<&CosmicPanelConfig> {
        let mut configs: Vec<_> = self
            .config_list
            .iter()
            .filter(|c| match &c.output {
                CosmicPanelOuput::All => true,
                CosmicPanelOuput::Name(n) => n == output_name,
                _ => false,
            })
            .collect();
        configs.sort_by_key(|b| std::cmp::Reverse(b.get_priority()));
        configs
    }

    pub fn cosmic_config() -> Result<Config, cosmic_config::Error> {
        Config::new(NAME, VERSION)
    }

    pub fn write_entries(&self) -> Result<(), cosmic_config::Error> {
        let config = Self::cosmic_config()?;
        let entry_names = self.config_list.iter().map(|c| c.name.clone()).collect::<Vec<_>>();
        config.set("entries", entry_names)?;
        for entry in &self.config_list {
            let config = Config::new(format!("{}.{}", NAME, entry.name).as_str(), VERSION)?;
            entry.write_entry(&config)?;
        }
        Ok(())
    }
}

impl Default for CosmicPanelContainerConfig {
    /// WMDE: the one bottom panel of `default_schema/fun.wmde.Panel*` in wmde-themes, which is
    /// where the default layout lives. This copy is a last resort for when neither the user's
    /// nor the system config can be read; a change to that schema is repeated here.
    fn default() -> Self {
        Self {
            config_list: vec![CosmicPanelConfig {
                name: "Panel".to_string(),
                anchor: crate::PanelAnchor::Bottom,
                anchor_gap: false,
                layer: Layer::Top,
                keyboard_interactivity: xdg_shell_wrapper_config::KeyboardInteractivity::OnDemand,
                size: crate::PanelSize::S,
                output: CosmicPanelOuput::All,
                background: CosmicPanelBackground::ThemeDefault,
                plugins_wings: Some((
                    vec!["fun.wmde.start-menu".to_string(), "fun.wmde.AppList".to_string()],
                    vec![
                        "fun.wmde.AppletStatusArea".to_string(),
                        "fun.wmde.AppletInputSources".to_string(),
                        "fun.wmde.AppletAudio".to_string(),
                        "fun.wmde.AppletNetwork".to_string(),
                        "fun.wmde.AppletModem".to_string(),
                        "fun.wmde.AppletBluetooth".to_string(),
                        "fun.wmde.AppletBattery".to_string(),
                        "fun.wmde.AppletTime".to_string(),
                        "fun.wmde.AppletNotifications".to_string(),
                    ],
                )),
                plugins_center: None,
                size_wings: None,
                size_center: None,
                expand_to_edges: true,
                padding_override: Some(0),
                spacing: 0,
                border_radius_override: Some(0),
                exclusive_zone: true,
                autohide: crate::AutoHide::Never,
                autohover_delay_ms: Some(500),
                margin: 0,
                opacity: 0.8,
                look: PanelLook::Bar,
                ..CosmicPanelConfig::default()
            }],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CosmicPanelContainerConfig;
    use crate::PanelAnchor;

    #[test]
    fn the_compiled_default_is_one_bottom_panel() {
        let config = CosmicPanelContainerConfig::default();
        assert_eq!(config.config_list.len(), 1);
        let panel = &config.config_list[0];
        assert_eq!(panel.name, "Panel");
        assert_eq!(panel.anchor, PanelAnchor::Bottom);
        let (start, end) = panel.plugins_wings.clone().unwrap();
        assert_eq!(start, ["fun.wmde.start-menu", "fun.wmde.AppList"]);
        assert_eq!(end.last().map(String::as_str), Some("fun.wmde.AppletNotifications"));
    }
}
