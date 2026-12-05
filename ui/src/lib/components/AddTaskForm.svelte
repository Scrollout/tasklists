<script lang="ts">
  import { addTask, type Task } from '#lib/api/client.ts';
  import { TASK_TITLE_MAX_GRAPHEMES } from '#lib/generated/limits.ts';
  import { m } from '#lib/paraglide/messages.js';
  import TitleForm from './TitleForm.svelte';

  interface Props {
    listId: string;
    onAdded: (task: Task) => void;
  }

  let { listId, onAdded }: Props = $props();
</script>

<TitleForm
  label={m.task_title_label()}
  buttonLabel={m.add_task_button()}
  max={TASK_TITLE_MAX_GRAPHEMES}
  send={(title: string, key: string) => addTask(listId, title, key)}
  onSuccess={onAdded}
/>
