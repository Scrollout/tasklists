<script lang="ts">
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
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
  const ordered = $derived([...tasks].sort((a, b) => a.position - b.position));

  /** A read that names no list: an unknown ID (`404`) or an address that is no list ID (`400`). */
  const NOT_A_LIST = new Set(['list-not-found', 'malformed-request']);

  /** Counts loads; a response of an earlier load is stale and dropped. */
  let latestLoad = 0;

  async function load(listId: string) {
    const thisLoad = ++latestLoad;
    view = { kind: 'loading' };
    const result = await getList(listId);
    if (thisLoad !== latestLoad) return;
    if (result.kind === 'ok') {
      // Opening a list remembers it in this browser (FR-025).
      rememberList(result.data, new Date());
      tasks = result.data.tasks;
      view = { kind: 'loaded', title: result.data.title };
    } else if (result.kind === 'problem' && NOT_A_LIST.has(result.problem.slug)) {
      view = { kind: 'not-found' };
    } else {
      view = { kind: 'failed' };
    }
  }

  /** Shows the stored task in place: same position, new status and version (FR-017, FR-020). */
  function replaceTask(changed: Task) {
    tasks = tasks.map((task) => (task.id === changed.id ? changed : task));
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
        <TaskItem {task} onChanged={replaceTask} />
      {/each}
    </ol>
  {/if}
  <AddTaskForm
    listId={page.params.listId ?? ''}
    onAdded={(task: Task) => (tasks = [...tasks, task])}
  />
{/if}
