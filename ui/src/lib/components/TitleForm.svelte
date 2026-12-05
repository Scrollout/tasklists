<script lang="ts" generics="T">
  import type { ApiResult } from '#lib/api/client.ts';
  import { writeFailureMessage } from '#lib/failure.ts';
  import { countGraphemes } from '#lib/graphemes.ts';
  import { m } from '#lib/paraglide/messages.js';
  import { Submission } from '#lib/submission.ts';
  import Notice from './Notice.svelte';

  interface Props {
    label: string;
    buttonLabel: string;
    max: number;
    send: (title: string, idempotencyKey: string) => Promise<ApiResult<T>>;
    onSuccess: (data: T) => void;
  }

  let { label, buttonLabel, max, send, onSuccess }: Props = $props();

  const uid = $props.id();
  const submission = new Submission();
  let title = $state('');
  let message = $state('');
  let saving = $state(false);
  const count = $derived(countGraphemes(title));

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (saving) return;
    saving = true;
    message = '';
    const submitted = title;
    const result = await send(submitted, submission.keyFor(submitted));
    saving = false;
    if (result.kind === 'ok') {
      submission.succeeded();
      // Text typed while the request was in flight is a new entry: keep it.
      if (title === submitted) title = '';
      onSuccess(result.data);
    } else {
      message = writeFailureMessage(result, max);
    }
  }
</script>

<form onsubmit={submit} class="title-form">
  <label for="{uid}-input">{label}</label>
  <div class="row">
    <input
      id="{uid}-input"
      type="text"
      autocomplete="off"
      bind:value={title}
      aria-describedby={message ? `${uid}-counter ${uid}-message` : `${uid}-counter`}
      aria-invalid={message ? 'true' : undefined}
    />
    <button type="submit" disabled={saving}>{saving ? m.saving() : buttonLabel}</button>
  </div>
  <p id="{uid}-counter" class="counter" class:over={count > max}>{m.counter({ count, max })}</p>
  <Notice id="{uid}-message">{message}</Notice>
</form>
