<script lang="ts">
  import type { Option } from './options'
  import { formatSize } from './text'

  interface Props {
    option: Option
    selected: string
    disabled: boolean
    /** From 0 to 1 while this tape is downloading */
    progress: number | null
  }
  let { option, selected = $bindable(), disabled, progress }: Props = $props()
</script>

<label class={{ disabled }}>
  <input type="radio" name="option" value={option.id} bind:group={selected} {disabled} />
  <span class="name">{option.label}</span>
  <span class="space">
    <span class={['tape', { downloading: progress !== null }]} style:width="{option.length * 100}%">
      <span class="fill" style:width="{(progress ?? 1) * 100}%"></span>
    </span>
  </span>
  <span class="size">{formatSize(option.size)}</span>
</label>

<style>
  label {
    display: grid;
    grid-template-columns: 4rem 1fr 8.5rem;
    align-items: center;
    gap: 0.75rem;
    padding: 0.3rem 0.5rem;
    margin-inline: -0.5rem;
    cursor: pointer;
  }

  .disabled {
    cursor: default;
  }

  /* Hidden to the eye only: keyboard and screen readers still use it */
  input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }

  label:has(:focus-visible) {
    outline: 2px solid var(--ink);
  }

  .tape {
    display: block;
    height: 1.1rem;
    box-sizing: border-box;
  }

  .fill {
    display: block;
    height: 100%;
    background: var(--tape-idle);
    transition: width 0.35s ease-out;
  }

  label:not(.disabled, :has(:checked)):hover .fill {
    background: color-mix(in srgb, var(--tape-idle), var(--tape) 35%);
  }

  label:has(:checked) .fill {
    background: var(--tape);
  }

  label:has(:checked) .name,
  label:has(:checked) .size {
    font-weight: 500;
  }

  .downloading {
    outline: 1px solid var(--tape);
  }

  .size {
    font-variant-numeric: tabular-nums;
  }

  @media (prefers-reduced-motion: reduce) {
    .fill {
      transition: none;
    }
  }
</style>
