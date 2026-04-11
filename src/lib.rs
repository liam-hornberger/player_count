use pumpkin_plugin_api::{Context, Plugin, PluginMetadata};
use pumpkin_plugin_api::command::{Command, CommandError};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::permission::{Permission, PermissionDefault};
use pumpkin_plugin_api::text::{TextComponent};
use tracing::*;


// ------------------------------ Base Plugin ------------------------------
struct PlayerCountPlugin;
impl Plugin for PlayerCountPlugin {
    fn new() -> Self {
        PlayerCountPlugin
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "PlayerCountPlugin".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["Bluepanda28".into()],
            description: "A simple plugin that counts players on the server".into(),
        }
    }

    fn on_load(&mut self, context: Context) -> pumpkin_plugin_api::Result<()> {
        info!("Player Count Plugin: Plugin Loaded!");


        context.register_permission(&Permission { 
            // This has to have the same name space as provided in your PluginMetadata
            node: "PlayerCountPlugin:playercount".to_string(),
            description: "Important Test Permission".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;

        context.register_command(init_command_tree(), "PlayerCountPlugin:playercount"); 

        Ok(())
    }

    fn on_unload(&mut self, _context: Context) -> pumpkin_plugin_api::Result<()> {
        info!("Player Count Plugin: Plugin Unloaded!");
        Ok(())
    }
}

// ------------------------------ Command ------------------------------

pub fn init_command_tree() -> Command {
    let names = ["playercount".to_string()];
    let description = "Counts players on the server";

    Command::new(&names, description).execute(PlayerCountExecutor)
}

struct PlayerCountExecutor;
impl CommandHandler for PlayerCountExecutor {
    fn handle(
        &self,
        sender: pumpkin_plugin_api::command::CommandSender,
        server: pumpkin_plugin_api::Server,
        _args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, CommandError> {
        // Checks Player Count
        let count = server.get_player_count();

        // Checks if someone is running the command or if it was executed in the console
        if let Some(_player) = sender.as_player() {
            // Fun formatted text
            let message = TextComponent::text(&format!("§6# of Players Online: §r§l§a{}", count));
            sender.send_message(message);
        } else {
            // Boring unformatted text for console
            let message = TextComponent::text(&format!("# of Players Online: {}", count));
            sender.send_message(message);
        }


        Ok(1)
    }
}

pumpkin_plugin_api::register_plugin!(PlayerCountPlugin);