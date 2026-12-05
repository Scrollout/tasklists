<script lang="ts">
  import type { Snippet } from 'svelte';
  import { initLocale } from '#lib/locale.ts';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import '../app.css';

  let { children }: { children: Snippet } = $props();

  initLocale(globalThis.location.search);
  document.documentElement.lang = getLocale();
</script>

<main>
  {@render children()}
</main>
