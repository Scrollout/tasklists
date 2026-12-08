<script lang="ts">
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import { SvelteMap } from 'svelte/reactivity';
  import { getList, type Task } from '#lib/api/client.ts';
  import AddTaskForm from '#lib/components/AddTaskForm.svelte';
  import Notice from '#lib/components/Notice.svelte';
  import TaskItem from '#lib/components/TaskItem.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { rememberList } from '#lib/your-lists.ts';

  type View =
    | { kind: 'loading' }
    | { kind: 'loaded'; title: string }
    | { kind: 'not-found' }
    | { kind: 'failed' };

  let view = $state<View>({ kind: 'loading' });
  let tasks = $state<Task[]>([]);
  /** The ID of the list shown, or null while a load is pending: tasks of other lists are ignored. */
  let shownListId: string | null = null;
  /**
   * Tasks System returned while no list was shown (a load pending, or it failed), newest version
   * of each. A load answered before such a response may arrive after it: the load then keeps the
   * newer version (spec 003 FR-007, Edge Cases).
   */
  let returnedWhileLoading = new SvelteMap<string, Task>();
  const ordered = $derived([...tasks].sort((a, b) => a.position - b.position));

  /** A read that names no list: an unknown ID (`404`) or an address that is no list ID (`400`). */
  const NOT_A_LIST = new Set(['list-not-found', 'malformed-request']);

  /** Counts loads; a response of an earlier load is stale and dropped. */
  let latestLoad = 0;

  async function load(listId: string) {
    const thisLoad = ++latestLoad;
    view = { kind: 'loading' };
    shownListId = null;
    const result = await getList(listId);
    if (thisLoad !== latestLoad) return;
    const returned = returnedWhileLoading;
    returnedWhileLoading = new SvelteMap();
    if (result.kind === 'ok') {
      // Opening a list remembers it in this browser (FR-025).
      rememberList(result.data, new Date());
      tasks = withNewer(result.data.tasks, returned, result.data.id);
      shownListId = result.data.id;
      view = { kind: 'loaded', title: result.data.title };
    } else if (result.kind === 'problem' && NOT_A_LIST.has(result.problem.slug)) {
      view = { kind: 'not-found' };
    } else {
      view = { kind: 'failed' };
    }
  }

  /**
   * The loaded tasks, each replaced by a newer version returned while the load was pending, plus
   * the tasks of this list added meanwhile (spec 003 FR-007, Edge Cases).
   */
  function withNewer(loaded: Task[], returned: Map<string, Task>, listId: string): Task[] {
    const kept = loaded.map((task) => {
      const later = returned.get(task.id);
      return later !== undefined && later.version > task.version ? later : task;
    });
    const added = [...returned.values()].filter(
      (task) => task.listId === listId && !kept.some((known) => known.id === task.id),
    );
    return [...kept, ...added];
  }

  /**
   * Shows a task System returned: a new one at its position, a known one in place with its new
   * status and version (FR-005, FR-017, FR-020). A response can arrive after a newer one (e.g. a
   * reload): a version not newer than the shown one is ignored, so each task shows once, at its
   * newest version (spec 003 FR-007). While no list is shown, the task waits for the next load
   * (`withNewer`). A new task of a list the user has left is ignored: the page shows only the list
   * opened last (US3 #1). A known task needs no such check: task IDs are UUIDs, so it belongs to
   * the shown list.
   */
  function showTask(returned: Task) {
    if (shownListId === null) {
      const waiting = returnedWhileLoading.get(returned.id);
      if (waiting === undefined || returned.version > waiting.version) {
        returnedWhileLoading.set(returned.id, returned);
      }
      return;
    }
    const shown = tasks.find((task) => task.id === returned.id);
    if (shown === undefined) {
      if (returned.listId === shownListId) tasks = [...tasks, returned];
    } else if (returned.version > shown.version) {
      tasks = tasks.map((task) => (task.id === returned.id ? returned : task));
    }
  }

  // Reload when only the list ID changes (client-side navigation between two lists).
  $effect(() => {
    void load(page.params.listId ?? '');
  });
</script>

<svelte:head>
  <title>{view.kind === 'loaded' ? `${view.title} - ${m.app_name()}` : m.app_name()}</title>
</svelte:head>

{#if view.kind === 'loading'}
  <Notice>{m.loading()}</Notice>
{:else if view.kind === 'not-found'}
  <h1>{m.list_not_found()}</h1>
  <p><a href={resolve('/')}>{m.create_new_list()}</a></p>
{:else if view.kind === 'failed'}
  <Notice>{m.loading_failed()}</Notice>
  <button type="button" onclick={() => load(page.params.listId ?? '')}>{m.try_again()}</button>
{:else}
  <h1>{view.title}</h1>
  <h2>{m.tasks_heading()}</h2>
  {#if ordered.length === 0}
    <p>{m.empty_list()}</p>
  {:else}
    <ol class="tasks">
      {#each ordered as task (task.id)}
        <TaskItem {task} onChanged={showTask} />
      {/each}
    </ol>
  {/if}
  <AddTaskForm listId={page.params.listId ?? ''} onAdded={showTask} />
{/if}
