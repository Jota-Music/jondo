use std::borrow::Borrow;
use std::collections::HashMap;
use std::hash::Hash;

use crate::shared::kernel::app::refresh::stale;

/// A remote resource: absent, in flight, failed, or ready.
///
/// One shape for every fetch keeps the page code from inventing a new trio of
/// `value`/`loading`/`error` fields per entity.
#[derive(Clone, Debug)]
pub struct Load<T> {
    pub value: Option<T>,
    pub loading: bool,
    pub error: Option<String>,
}

impl<T> Default for Load<T> {
    fn default() -> Self {
        Self {
            value: None,
            loading: false,
            error: None,
        }
    }
}

impl<T> Load<T> {
    pub fn ready(value: T) -> Self {
        Self {
            value: Some(value),
            loading: false,
            error: None,
        }
    }

    pub fn begin(&mut self) {
        self.loading = true;
        self.error = None;
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn settle(&mut self, result: Result<T, String>) {
        match result {
            Ok(value) => {
                self.value = Some(value);
                self.error = None;
            }
            Err(error) => {
                self.value = None;
                self.error = Some(error);
            }
        }
        self.loading = false;
    }
}

impl<T> Load<Vec<T>> {
    pub fn list(&self) -> &[T] {
        self.value.as_deref().unwrap_or_default()
    }

    pub fn empty(&self) -> bool {
        self.list().is_empty()
    }
}

/// Keyed [`Load`]s: what a page asks for by id, fetched once unless it failed.
#[derive(Clone, Debug)]
pub struct Pending<K, V> {
    entries: HashMap<K, Load<V>>,
}

impl<K, V> Default for Pending<K, V> {
    fn default() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }
}

impl<K: Eq + Hash + Clone, V> Pending<K, V> {
    pub fn value<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.entries.get(key).and_then(|entry| entry.value.as_ref())
    }

    pub fn value_mut<Q>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.entries
            .get_mut(key)
            .and_then(|entry| entry.value.as_mut())
    }

    pub fn entry<Q>(&self, key: &Q) -> Option<&Load<V>>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.entries.get(key)
    }

    pub fn loading<Q>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.entries.get(key).is_some_and(|entry| entry.loading)
    }

    pub fn failed<Q>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.entries
            .get(key)
            .is_some_and(|entry| entry.error.is_some())
    }

    /// True while the resource must not be requested again: ready, in flight
    /// or already failed.
    pub fn waiting<Q>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.entries
            .get(key)
            .is_some_and(|entry| entry.value.is_some() || entry.loading || entry.error.is_some())
    }

    /// Marks the fetch in flight. Returns false when one is already on its way,
    /// so the caller can skip the request. A value already on screen stays put
    /// and a previous error is cleared: the page keeps painting what it has
    /// while the new one lands instead of blanking to a skeleton.
    pub fn fetch<Q>(&mut self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized + ToOwned<Owned = K>,
    {
        let entry = self.entries.entry(key.to_owned()).or_default();
        if entry.loading {
            return false;
        }
        entry.begin();
        true
    }

    pub fn ready(&mut self, key: K, value: V) {
        self.entries.insert(key, Load::ready(value));
    }

    /// Paints the disk copy of a key, if one exists, and answers whether the
    /// source must still be asked: nothing was cached, or the copy is past the
    /// window given. The one contract every cached entity receives.
    pub fn paint(&mut self, key: K, disk: Option<(V, i64)>, fresh_for: i64) -> bool {
        if let Some((value, saved)) = disk {
            self.ready(key, value);
            if !stale(saved, fresh_for) {
                return false;
            }
        }

        true
    }

    pub fn fail(&mut self, key: K, error: impl Into<String>) {
        let entry = self.entries.entry(key).or_default();
        entry.loading = false;
        entry.error = Some(error.into());
    }

    /// Drops the children of a parent, whose ids are no longer valid.
    pub fn remove<Q>(&mut self, key: &Q)
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.entries.remove(key);
    }

    pub fn retain(&mut self, mut keep: impl FnMut(&K) -> bool) {
        self.entries.retain(|key, _| keep(key));
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.entries.keys()
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.entries
            .values()
            .filter_map(|entry| entry.value.as_ref())
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut V> {
        self.entries
            .values_mut()
            .filter_map(|entry| entry.value.as_mut())
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.entries
            .iter()
            .filter_map(|(key, entry)| entry.value.as_ref().map(|value| (key, value)))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::Pending;
    use crate::shared::kernel::app::clock::now_ms;

    #[test]
    fn paint_answers_whether_the_source_must_be_asked() {
        let mut pending = Pending::<String, u8>::default();
        let now = now_ms();

        assert!(
            pending.paint("miss".to_owned(), None, 60_000),
            "a miss asks"
        );
        assert!(
            !pending.paint("fresh".to_owned(), Some((1, now)), 60_000),
            "a fresh copy keeps the page"
        );
        assert_eq!(pending.value("fresh"), Some(&1));
        assert!(
            pending.paint("old".to_owned(), Some((2, now - 120_000)), 60_000),
            "an old copy asks again"
        );
        assert_eq!(
            pending.value("old"),
            Some(&2),
            "the old copy still paints while the new one lands"
        );
    }

    #[test]
    fn a_fetch_over_a_ready_value_keeps_it_on_screen() {
        let mut pending = Pending::<String, u8>::default();
        pending.ready("a".to_owned(), 1);

        assert!(pending.fetch("a"), "a ready entry can be fetched again");
        assert_eq!(
            pending.value("a"),
            Some(&1),
            "the value under the fetch stays for the page to paint"
        );
        assert!(pending.loading("a"));
        assert!(!pending.fetch("a"), "one fetch at a time");
    }

    #[test]
    fn a_failed_fetch_keeps_the_value_it_already_had() {
        let mut pending = Pending::<String, u8>::default();
        pending.ready("a".to_owned(), 1);
        pending.fetch("a");

        pending.fail("a".to_owned(), "offline");
        assert_eq!(pending.value("a"), Some(&1));
        assert!(!pending.loading("a"));
        assert!(pending.failed("a"));
    }
}
