<script lang="ts">
  import { createList, type TaskList } from '$lib/api/client';
  import { LIST_TITLE_MAX_GRAPHEMES } from '$lib/generated/limits';
  import { m } from '$lib/paraglide/messages.js';
  import TitleForm from './TitleForm.svelte';

  interface Props {
    onCreated: (list: TaskList) => void;
  }

  let { onCreated }: Props = $props();
</script>

<TitleForm
  label={m.list_title_label()}
  buttonLabel={m.create_list_button()}
  max={LIST_TITLE_MAX_GRAPHEMES}
  send={createList}
  onSuccess={onCreated}
/>
