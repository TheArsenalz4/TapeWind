<script lang="ts">
  import { currentTheme, setTheme, type Theme } from './engine'

  const THEMES: { id: Theme; label: string }[] = [
    { id: 'system', label: 'Automático' },
    { id: 'light', label: 'Claro' },
    { id: 'dark', label: 'Oscuro' },
  ]

  let theme = $state<Theme>()
  currentTheme().then((current) => (theme = current))
</script>

<div class="picker" role="radiogroup" aria-label="Tema">
  {#each THEMES as { id, label } (id)}
    <label>
      <input type="radio" name="theme" value={id} bind:group={theme} onchange={() => setTheme(id)} />
      {label}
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
</style>
