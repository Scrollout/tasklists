// Reactive stand-in for `$app/state`, so tests can change the route params like a navigation.
export const page = $state({ params: { listId: 'list-id-under-test' } });
