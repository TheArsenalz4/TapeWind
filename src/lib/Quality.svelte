<script lang="ts">
  import type { Option } from './options'
  import { t } from './language.svelte'

  interface Props {
    option: Option
    selected: string
    disabled: boolean
  }
  let { option, selected = $bindable(), disabled }: Props = $props()
</script>

<label class={{ disabled }}>
  <input type="radio" name="option" value={option.id} bind:group={selected} {disabled} />
  <span class="name">{option.label}</span>
  <span class="size">{t().size(option.size)}</span>
</label>

<style>
  label {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: 0 0.5rem;
    padding: 0.75rem 0.9rem;
    border: 1.5px solid transparent;
    border-radius: 10px;
    background: var(--surface);
    font-variant-numeric: tabular-nums;
    cursor: pointer;
  }

  /* Hidden to the eye only: keyboard and screen readers still use it */
  input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }

  .name {
    font-weight: 500;
  }

  .size {
    color: var(--ink-soft);
  }

  label:hover {
    border-color: var(--line);
  }

  .disabled {
    border-color: transparent;
    opacity: 0.55;
    cursor: default;
  }

  label:has(:checked) {
    border-color: transparent;
    background: var(--accent);
    color: var(--on-accent);
    opacity: 1;
  }

  label:has(:checked) .size {
    color: inherit;
  }

  /* Not only color tells which one is chosen */
  label:has(:checked) .name::before {
    content: '✓ ' / '';
  }

  label:has(:focus-visible) {
    outline: 3px solid var(--accent);
    outline-offset: 2px;
  }
</style>
