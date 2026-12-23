use std::collections::HashMap;

use domain::{
    errors::DomainError,
    models::{CastMember, CrewMember, ExternalPersonId, IndexableDocument, Person, PersonId},
};

use crate::movies::{commands::EnrichMovieCommand, deps::EnrichMovieDeps};

pub async fn execute(deps: &EnrichMovieDeps, cmd: EnrichMovieCommand) -> Result<(), DomainError> {
    let persons = extract_persons(&cmd.profile.cast, &cmd.profile.crew);
    if !persons.is_empty() {
        deps.person_command.upsert_batch(&persons).await?;
    }

    let Some(movie) = deps.movie_query.get_movie_by_id(&cmd.movie_id).await? else {
        tracing::warn!(movie_id = %cmd.movie_id.value(), "enrich_movie: movie not found, skipping");
        return Ok(());
    };

    let persons_indexed = persons.len();
    let docs = std::iter::once(IndexableDocument::Movie {
        id: cmd.movie_id.clone(),
        movie: Box::new(movie),
        profile: Some(Box::new(cmd.profile)),
    })
    .chain(persons.into_iter().map(|person| IndexableDocument::Person {
        id: person.id().clone(),
        person: Box::new(person),
    }))
    .collect::<Vec<_>>();
    deps.search_command.index_many(&docs).await?;

    // The stored profile marks enrichment as done, so it is written only once
    // the movie and its people are searchable.
    if let Some(IndexableDocument::Movie {
        profile: Some(profile),
        ..
    }) = docs.first()
    {
        deps.movie_profile.upsert(profile).await?;
    }

    tracing::info!(
        movie_id = %cmd.movie_id.value(),
        persons = persons_indexed,
        "enrich_movie: search index updated and profile stored"
    );
    Ok(())
}

fn extract_persons(cast: &[CastMember], crew: &[CrewMember]) -> Vec<Person> {
    let mut seen: HashMap<u64, Person> = HashMap::new();

    for member in cast {
        seen.entry(member.tmdb_person_id).or_insert_with(|| {
            let ext = ExternalPersonId::new(format!("tmdb:{}", member.tmdb_person_id));
            Person::basic(
                PersonId::from_external(&ext),
                ext,
                member.name.clone(),
                Some("Acting".to_string()),
                member.profile_path.clone(),
            )
        });
    }

    for member in crew {
        seen.entry(member.tmdb_person_id).or_insert_with(|| {
            let ext = ExternalPersonId::new(format!("tmdb:{}", member.tmdb_person_id));
            Person::basic(
                PersonId::from_external(&ext),
                ext,
                member.name.clone(),
                Some(member.department.clone()),
                member.profile_path.clone(),
            )
        });
    }

    seen.into_values().collect()
}
