<script lang="ts">
  import { setTaskStatus, type Task, type TaskStatus } from '#lib/api/client.ts';
  import { writeFailureMessage } from '#lib/failure.ts';
  import { TASK_TITLE_MAX_GRAPHEMES } from '#lib/generated/limits.ts';
  import { m } from '#lib/paraglide/messages.js';
  import { Submission } from '#lib/submission.ts';
  import Notice from './Notice.svelte';

  interface Props {
    task: Task;
    /** Receives the task as stored: after a change, or the current one after a conflict. */
    onChanged: (task: Task) => void;
  }

  let { task, onChanged }: Props = $props();

  interface Change {
    status: TaskStatus;
    version: number;
  }

  const uid = $props.id();
  const submission = new Submission();
  let saving = $state(false);
  let message = $state('');
  /** The change that failed to save; "try again" resends it unchanged (FR-019). */
  let failed = $state<Change | null>(null);
  const done = $derived(task.status === 'done');

  async function send(change: Change) {
    saving = true;
    message = '';
    failed = null;
    // Same change → same key, so a retry after a lost response cannot apply it twice.
    const key = submission.keyFor(`${change.status}@${change.version}`);
    const result = await setTaskStatus(task, change.status, change.version, key);
    saving = false;
    if (result.kind === 'ok') {
      submission.succeeded();
      onChanged(result.data);
    } else if (
      result.kind === 'problem' &&
      result.problem.slug === 'task-changed' &&
      result.problem.currentTask !== undefined
    ) {
      // Another user changed the task first (FR-018): show its current status.
      submission.succeeded();
      onChanged(result.problem.currentTask);
      message = m.changed_by_another_user();
    } else {
      message = writeFailureMessage(result, TASK_TITLE_MAX_GRAPHEMES, m.status_saving_failed);
      // The same request cannot succeed for a task that is gone, or for a stale version without
      // the current task to show: the message says to reload.
      const final =
        result.kind === 'problem' &&
        (result.problem.slug === 'task-not-found' || result.problem.slug === 'task-changed');
      failed = final ? null : change;
    }
  }

  function toggle(event: MouseEvent) {
    // The checkbox shows the stored status only: it changes when the server confirms.
    event.preventDefault();
    if (saving) return;
    void send({ status: done ? 'open' : 'done', version: task.version });
  }

  function retry() {
    if (failed !== null && !saving) void send(failed);
  }
</script>

<li class="task" aria-busy={saving}>
  <input
    id="{uid}-status"
    type="checkbox"
    checked={done}
    onclick={toggle}
    aria-label={done ? m.mark_open({ title: task.title }) : m.mark_done({ title: task.title })}
    aria-describedby={message ? `${uid}-message` : undefined}
  />
  <label for="{uid}-status" class="task-title">{task.title}</label>
  <span class="task-status">{done ? m.status_done() : m.status_open()}</span>
  <Notice id="{uid}-message">{message}</Notice>
  {#if failed !== null}
    <button type="button" onclick={retry} disabled={saving}>{m.try_again()}</button>
  {/if}
</li>
