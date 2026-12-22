<script lang="ts" generics="Id extends string">
  interface Props {
    name: string
    label: string
    options: { id: Id; label: string; title?: string }[]
    value: Id | undefined
    onchange: (id: Id) => void
  }
  let { name, label, options, value, onchange }: Props = $props()
</script>

<div class="picker" role="radiogroup" aria-label={label}>
  {#each options as option (option.id)}
    <label title={option.title}>
      <input
        type="radio"
        {name}
        value={option.id}
        checked={option.id === value}
        aria-label={option.title}
        onchange={() => onchange(option.id)}
      />
      {option.label}
    </label>
  {/each}
</div>

<style>
  .picker {
    display: flex;
    font-size: 0.9rem;
  }

  label {
    position: relative;
    padding: 0.35rem 0.7rem;
    border-radius: 8px;
    color: var(--ink-soft);
    cursor: pointer;
  }

  label:hover {
    color: var(--ink);
  }

  label:has(:checked) {
    background: var(--surface);
    color: var(--ink);
    font-weight: 500;
  }

  label:has(:focus-visible) {
    outline: 3px solid var(--accent);
  }

  input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }

  @media (max-width: 560px) {
    label {
      padding-inline: 0.5rem;
    }
  }
</style>
