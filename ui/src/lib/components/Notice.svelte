<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    id?: string;
    children?: Snippet;
  }

  let { id, children }: Props = $props();
</script>

<div {id} class="notice" aria-live="polite" aria-atomic="true">
  {@render children?.()}
</div>
