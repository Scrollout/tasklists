<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import type { TaskList } from '#lib/api/client.ts';
  import CreateListForm from '#lib/components/CreateListForm.svelte';
  import YourLists from '#lib/components/YourLists.svelte';
  import { m } from '#lib/paraglide/messages.js';
</script>

<svelte:head>
  <title>{m.app_name()}</title>
</svelte:head>

<h1>{m.home_heading()}</h1>
<CreateListForm
  onCreated={(list: TaskList) => void goto(resolve('/lists/[listId]', { listId: list.id }))}
/>
<YourLists />
