pub mod commands;

use async_trait::async_trait;
use calcbot_attrs::Info;
use crate::{
    commands::{Command, Context, Info},
    component::delete_row,
    database::Database,
    error::Error,
    global::State,
};
use std::sync::Arc;
use tokio::sync::Mutex;

/// Get information on how to use a command in a neat embed, like this!
///
/// A command's help embed contains the following information:
///
/// - **Description**: A brief explanation of what the command does.
/// - **Syntax**: Shows you how to use the command, including all pieces of data you must provide
/// for it to work.
/// - **Examples**: A list of example uses of the command that you can run right away to see it in
/// action.
/// - **Shorthand**: Shows the shortest possible way to run the command, by taking the shortest
/// **Aliases** from the command and its parent commands.
/// - **Aliases**: A list of alternative (usually shorter) names for the command you can use to
/// trigger the command.
/// - **Children commands**: If the command has subcommands, they are listed here.
///
/// For a list of all commands, run `{prefix}help commands`.
#[derive(Clone, Info)]
#[info(
    category = "Resources",
    aliases = ["help", "h"],
    syntax = ["[command]"],
    examples = ["calculate stats"],
    children = [commands::Commands],
)]
pub struct Help;

#[async_trait]
impl Command for Help {
    async fn execute<'c>(
        &'c self,
        state: &Arc<State>,
        _: &Arc<Mutex<Database>>,
        ctxt: Context<'c>,
    ) -> Result<(), Error> {
        // extract the path to the command the user wants help with
        let mut path = ctxt.raw_input.split_whitespace().peekable();
        let embed = match state.commands.find_command(&mut path) {
            Some(cmd) => cmd.info(),
            None => self.info(),
        }.build_embed(ctxt.prefix);

        ctxt.trigger.reply(&state.http)
            .embeds(&[embed])
            .components(&[delete_row(ctxt.trigger.author_id())])
            .await?;
        Ok(())
    }
}
