use std::collections::{BTreeMap, HashMap};

use crate::catalog::domain::{ArtistView, Source};
use crate::library::domain::{ChannelView, Follow, FollowKind, UserView};

#[cfg(test)]
#[path = "follow.test.rs"]
mod tests;

pub(crate) fn toggle(
    follows: &mut Vec<Follow>,
    follows_at: &mut BTreeMap<String, i64>,
    follow_graves: &mut BTreeMap<String, i64>,
    follow: &Follow,
) -> bool {
    let target = follow.target().to_owned();
    if target.is_empty() {
        return false;
    }

    let mut follow = follow.clone();
    follow.id = Follow::key(follow.kind, &target);
    if follow.name.is_empty() {
        follow.name = target;
    }

    if follow.source.is_none() {
        follow.source = Some(match follow.kind {
            FollowKind::Channel => Source::YouTube,
            _ => Source::Spotify,
        });
    }

    let now = crate::shared::kernel::app::clock::now_ms();
    if let Some(position) = follows
        .iter()
        .position(|item| item.id.eq_ignore_ascii_case(&follow.id))
    {
        follows.remove(position);
        follows_at.remove(&follow.id);
        follow_graves.insert(follow.id.clone(), now);
    } else {
        follows_at.insert(follow.id.clone(), now);
        follows.push(follow);
    }

    true
}

pub(crate) fn merge<'a>(
    follows: &[Follow],
    library: &[Follow],
    friends: &[String],
    artist: impl Fn(&str) -> Option<&'a ArtistView>,
    channel: impl Fn(&str) -> Option<&'a ChannelView>,
    user: impl Fn(&str) -> Option<&'a UserView>,
) -> Vec<Follow> {
    let mut entries: Vec<Follow> = Vec::new();
    let mut positions = HashMap::<String, usize>::new();
    let mut add = |follow: Follow| {
        if follow.id.is_empty() {
            return;
        }

        let key = follow.id.to_lowercase();
        if let Some(&index) = positions.get(&key) {
            let current = &mut entries[index];
            if (current.name.trim().is_empty()
                || current.name == current.target()
                || current.name == current.id)
                && !follow.name.trim().is_empty()
            {
                current.name = follow.name;
            }
            if current.image.as_deref().is_none_or(str::is_empty) {
                current.image = follow.image;
            }
            return;
        }

        positions.insert(key, entries.len());
        entries.push(follow);
    };

    for follow in follows {
        add(follow.clone());
    }

    for follow in library {
        add(Follow {
            id: Follow::key(follow.kind, &follow.id),
            name: follow.name.clone(),
            image: follow.image.clone(),
            kind: follow.kind,
            source: follow.source.or(Some(Source::Spotify)),
        });
    }

    for username in friends {
        add(Follow {
            id: crate::catalog::domain::id::user(username),
            name: username.clone(),
            image: None,
            kind: FollowKind::User,
            source: Some(Source::Spotify),
        });
    }

    for follow in &mut entries {
        let target = &follow.id;
        match follow.kind {
            FollowKind::Artist => {
                if let Some(artist) = artist(target) {
                    if !artist.name.is_empty() {
                        follow.name = artist.name.clone();
                    }

                    if follow.image.is_none() {
                        follow.image = artist.image.clone();
                    }
                }
            }
            FollowKind::Channel => {
                if let Some(channel) = channel(target) {
                    if !channel.name.is_empty() {
                        follow.name = channel.name.clone();
                    }

                    if follow.image.is_none() {
                        follow.image = channel.avatar.clone();
                    }
                }
            }
            FollowKind::User => {
                if let Some(user) = user(target) {
                    if !user.name.trim().is_empty() && user.name != follow.target() {
                        follow.name = user.name.clone();
                    }

                    if follow.image.is_none() {
                        follow.image = user.image.clone();
                    }
                }
            }
        }
    }

    entries
}
