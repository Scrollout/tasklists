<script lang="ts">
  import { createList, type TaskList } from '#lib/api/client.ts';
  import { LIST_TITLE_MAX_GRAPHEMES } from '#lib/generated/limits.ts';
  import { m } from '#lib/paraglide/messages.js';
  import { rememberList } from '#lib/your-lists.ts';
  import TitleForm from './TitleForm.svelte';

  interface Props {
    onCreated: (list: TaskList) => void;
  }

  let { onCreated }: Props = $props();

  /** Remembers the new list in this browser (FR-025), then hands it on. */
  function created(list: TaskList) {
    rememberList(list, new Date());
    onCreated(list);
  }
</script>

<TitleForm
  label={m.list_title_label()}
  buttonLabel={m.create_list_button()}
  max={LIST_TITLE_MAX_GRAPHEMES}
  send={createList}
  onSuccess={created}
/>
