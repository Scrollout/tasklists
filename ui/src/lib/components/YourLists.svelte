<script lang="ts">
  import { resolve } from '$app/paths';
  import { m } from '#lib/paraglide/messages.js';
  import { loadYourLists } from '#lib/your-lists.ts';

  const uid = $props.id();
  // Read once when the home page opens; nothing on this page changes the remembered lists.
  const lists = loadYourLists() ?? [];
</script>

{#if lists.length > 0}
  <section aria-labelledby="{uid}-heading">
    <h2 id="{uid}-heading">{m.your_lists_heading()}</h2>
    <ul class="your-lists">
      {#each lists as list (list.id)}
        <li><a href={resolve('/lists/[listId]', { listId: list.id })}>{list.title}</a></li>
      {/each}
    </ul>
  </section>
{/if}
