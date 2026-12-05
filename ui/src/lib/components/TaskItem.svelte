<script lang="ts">
  import type { Task } from '$lib/api/client';
  import { m } from '$lib/paraglide/messages.js';

  interface Props {
    task: Task;
  }

  let { task }: Props = $props();
</script>

<li class="task">
  <span class="task-title">{task.title}</span>
  <span class="task-status">{task.status === 'done' ? m.status_done() : m.status_open()}</span>
</li>
