use crate::prelude::*;
use nom::{IResult, Parser, character::complete::multispace1, combinator::opt, sequence::preceded};
use xml_mut_data::Mutation;

pub fn mutation<'a>(s: &'a str) -> IResult<&'a str, Mutation<'a>> {
    let (s, get_clause) = get_clause(s)?;
    let (s, where_clause) = opt(preceded(multispace1, where_clause)).parse(s)?;
    let mem = s;
    let (s, set_clause) = opt(preceded(multispace1, set_clause)).parse(s)?;
    let (s, delete_clause) = opt(preceded(multispace1, delete_clause)).parse(s)?;

    if set_clause.is_none() && delete_clause.is_none() {
        return Err(nom::Err::Error(nom::error::Error {
            code: nom::error::ErrorKind::Permutation,
            input: mem,
        }));
    }

    Ok((
        s,
        Mutation {
            get_clause,
            where_clause,
            set_clause,
            delete_clause,
        },
    ))
}
