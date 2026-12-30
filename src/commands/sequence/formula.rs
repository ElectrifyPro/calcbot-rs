use async_trait::async_trait;
use calcbot_attrs::Info;
use ordinal::ToOrdinal;
use crate::{
    arg_parse::{Parse, Parser, Word, parse_args_full},
    commands::{Command, Context, Info},
    database::Database,
    error::Error,
    global::State,
};
use std::sync::Arc;
use tokio::sync::Mutex;

struct Start {
    n: i64,
    value: i64,
}

impl<'a> Parse<'a> for Start {
    fn parse(parser: &mut Parser<'a>) -> Result<Self, Error> {
        let word = Word::parse(parser)?.0;
        if let Some((n, value)) = word.split_once(',') {
            let n = n.parse::<i64>()
                .map_err(|_| Error::String(format!("**Couldn't convert the n-index `{n}` to an integer.**")))?;
            value.parse::<i64>()
                .map(|value| Start { n, value })
                .map_err(|_| Error::String(format!(
                    "**Couldn't convert the {} term `{value}` to an integer.**",
                    n.to_ordinal(),
                )))
        } else {
            word.parse::<i64>()
                .map(|value| Start { n: 1, value })
                .map_err(|_| Error::String(format!("**Couldn't convert the starting term `{word}` to an integer.**")))
        }
    }
}

enum Change {
    Difference(i64),
    Factor(i64),
}

impl<'a> Parse<'a> for Change {
    fn parse(parser: &mut Parser<'a>) -> Result<Self, Error> {
        let mut is_factor = false;
        let mut clone = parser.clone();
        if clone.next_char() == Some('*') {
            *parser = clone;
            is_factor = true;
        }

        i64::parse(parser)
            .map(|num| if is_factor {
                Change::Factor(num)
            } else {
                Change::Difference(num)
            })
    }
}

/// Given the nth term of a sequence, and the common difference / factor between the terms of the
/// sequence, returns the general formula `f(n)` that represents the sequence.
///
/// See also:
///
/// - `{prefix}sequence formula2` = compute the general formula given two terms of a sequence and
/// where they are located in the sequence.
/// - `{prefix}sequence formulan` = compute the general formula given any number of adjacent terms.
#[derive(Clone, Info)]
#[info(
    aliases = ["formula", "form", "f"],
    syntax = ["<first term> [+]<common difference>", "<first term> *<common factor>", "<n>,<nth term> [+]<common difference>", "<n>,<nth term> *<common factor>"],
    examples = ["11 4", "2 -2", "5 *-8", "2,18 *3"],
    parent = super::Sequence,
)]
pub struct Formula;

#[async_trait]
impl Command for Formula {
    async fn execute<'c>(
        &'c self,
        state: &Arc<State>,
        _database: &Arc<Mutex<Database>>,
        ctxt: Context<'c>,
    ) -> Result<(), Error> {
        let (start, change) = parse_args_full::<(Start, Change)>(ctxt.raw_input)
            .map_err(|err| if matches!(err, Error::NoArgument) {
                (self.info().build_embed(ctxt.prefix), ctxt.trigger.author_id()).into()
            } else {
                err
            })?;

        let start_n = start.n;
        let start_n_ord = start_n.to_ordinal();
        let start_value = start.value;

        match change {
            Change::Difference(difference) => {
                // derived from y - (start_value + difference) = ((start_value + difference) - start_value) * (x - (start_i + 1))
                let slope = difference;
                let y_intercept = start_value - difference * start_n;

                ctxt.trigger.reply(&state.http)
                    .content(&format!(
                        "**Arithmetic sequence** where **{start_n_ord} term** is `f({start_n}) = {start_value}` and **common difference** is {difference}\nf(n) = {slope}n{}",
                        match y_intercept {
                            ..0 => format!(" - {}", y_intercept.abs()),
                            0 => String::new(),
                            1.. => format!(" + {y_intercept}"),
                        }))
                    .await?;
            },
            Change::Factor(factor) => {
                ctxt.trigger.reply(&state.http)
                    .content(&format!(
                        "**Geometric sequence** where **{start_n_ord} term** is `f({start_n}) = {start_value}` and **common factor** is {factor}\nf(n) = {start_value} * {factor}^{}",
                        match start_n {
                            ..0 => format!("(n + {})", start_n.abs()),
                            0 => "n".to_string(),
                            1.. => format!("(n - {start_n})"),
                        },
                    ))
                    .await?;
            },
        }

        Ok(())
    }
}
