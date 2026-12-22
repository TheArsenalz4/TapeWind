<script lang="ts">
  import { tick } from 'svelte'
  import {
    analyze,
    cancel,
    chooseFolder,
    currentFolder,
    currentTheme,
    download,
    openFolder,
    setTheme,
    toEngineError,
    updateEngine,
    type Analysis,
    type EngineError,
    type Folder,
    type Progress,
    type Saved,
    type Theme,
    type Update,
  } from './lib/engine'
  import Cassette from './lib/Cassette.svelte'
  import { changeLanguage, getLanguage, t } from './lib/language.svelte'
  import { defaultOption, mayNotPlay, toOptions } from './lib/options'
  import Picker from './lib/Picker.svelte'
  import Quality from './lib/Quality.svelte'

  let link = $state('')
  let status = $state<'idle' | 'searching' | 'ready' | 'downloading' | 'done'>('idle')
  let video = $state.raw<Analysis | null>(null)
  let selected = $state('')
  let progress = $state.raw<Progress | null>(null)
  let saved = $state.raw<Saved | null>(null)
  let error = $state.raw<EngineError | null>(null)
  let cancelling = $state(false)
  let folder = $state.raw<Folder | null>(null)
  let updating = $state(false)
  /** The result of the last update */
  let updated = $state.raw<Update | null>(null)
  let theme = $state<Theme>()

  let linkField = $state<HTMLInputElement>()
  let mainButton = $state<HTMLButtonElement>()
  let cancelButton = $state<HTMLButtonElement>()
  let folderButton = $state<HTMLButtonElement>()

  const options = $derived(video ? toOptions(video) : { videos: [], audios: [] })
  const option = $derived([...options.videos, ...options.audios].find(({ id }) => id === selected))
  const busy = $derived(status === 'searching' || status === 'downloading' || updating)

  const fraction = $derived.by(() => {
    if (status !== 'downloading') return null
    if (!progress) return 0
    if (progress.stage !== 'downloading') return 1
    return progress.total ? progress.downloaded / progress.total : 0
  })

  /** The big text between the reels */
  const reading = $derived.by(() => {
    if (!option) return ''
    if (status === 'done') return t().done
    if (status !== 'downloading') return t().size(option.size)
    if (progress?.stage === 'downloading' && progress.total === null) {
      return t().size(progress.downloaded)
    }
    return `${Math.floor((fraction ?? 0) * 100)} %`
  })

  currentFolder().then((current) => (folder = current))
  currentTheme().then((current) => (theme = current))

  async function search(event?: Event) {
    event?.preventDefault()
    if (busy) return
    status = 'searching'
    error = null
    updated = null
    saved = null
    video = null
    try {
      video = await analyze(link)
      const { videos, audios } = toOptions(video)
      selected = defaultOption(videos, audios)?.id ?? ''
      status = 'ready'
    } catch (cause) {
      error = toEngineError(cause)
      status = 'idle'
    }
  }

  async function pasted() {
    // The field gets the text just after this event
    await tick()
    setTimeout(search)
  }

  async function start() {
    if (!option || busy) return
    status = 'downloading'
    progress = null
    error = null
    updated = null
    saved = null
    cancelling = false
    // The button that had the focus disappears, so the keyboard continues on its replacement
    await tick()
    cancelButton?.focus()
    try {
      saved = await download(option.choice, (update) => (progress = update))
      status = 'done'
      await tick()
      folderButton?.focus()
    } catch (cause) {
      error = toEngineError(cause)
      status = 'ready'
      await tick()
      mainButton?.focus()
    }
  }

  function stop() {
    cancelling = true
    cancel()
  }

  async function attempt(action: () => Promise<void>) {
    error = null
    try {
      await action()
    } catch (cause) {
      error = toEngineError(cause)
    }
  }

  const changeFolder = () =>
    attempt(async () => {
      folder = await chooseFolder(t().chooseFolder)
      // "Saved in" refers to the previous folder
      if (status === 'done') status = 'ready'
    })

  async function update() {
    if (busy) return
    updating = true
    updated = null
    await attempt(async () => {
      updated = await updateEngine()
    })
    updating = false
    // The button was in the error message, which is gone
    await tick()
    ;(video ? mainButton : linkField)?.focus()
  }
</script>

{#snippet messages()}
  <p role="status">
    {#if status === 'searching'}{t().searching}{:else if updating}{t().updating}{:else if updated}{t().updateResult(updated)}{/if}
  </p>
  <div role="alert">
    {#if error && t().errorOf(error)}
      <p class="error">{t().errorOf(error)}</p>
      <!-- YouTube changes often, and an old yt-dlp can fail in ways we do not recognize -->
      {#if error.kind === 'rejected' || error.kind === 'unexpected'}
        <button type="button" onclick={update} disabled={busy}>{t().updateEngine}</button>
      {/if}
      {#if error.kind === 'unexpected'}
        <details>
          <summary>{t().details}</summary>
          <pre>{error.detail}</pre>
        </details>
      {/if}
    {/if}
  </div>
{/snippet}

<main>
  <header>
    <h1>Tapewind</h1>
    <Picker
      name="theme"
      label={t().theme}
      options={(['system', 'light', 'dark'] as const).map((id) => ({ id, label: t().themes[id] }))}
      value={theme}
      onchange={(next) => {
        theme = next
        setTheme(next)
      }}
    />
    <Picker
      name="language"
      label={t().language}
      options={[
        { id: 'es', label: 'ES', title: 'Español' },
        { id: 'en', label: 'EN', title: 'English' },
      ]}
      value={getLanguage()}
      onchange={changeLanguage}
    />
  </header>

  <form onsubmit={search}>
    <label class="hidden" for="link">{t().pasteLink}</label>
    <!-- svelte-ignore a11y_autofocus -->
    <input
      id="link"
      bind:this={linkField}
      type="text"
      inputmode="url"
      placeholder={t().pasteLink}
      autocomplete="off"
      spellcheck="false"
      autofocus
      bind:value={link}
      onpaste={pasted}
      readonly={busy}
    />
    <button type="submit" disabled={busy || !link.trim()}>{t().search}</button>
  </form>

  <!-- Messages go next to what caused them: the link, or the download below -->
  <div class="messages top">{#if !video}{@render messages()}{/if}</div>

  <Cassette
    {video}
    tape={option?.length ?? 0}
    done={status === 'done' ? 1 : (fraction ?? 0)}
    spinning={status === 'downloading'}
    {reading}
  />

  {#if video}
    <div
      role="radiogroup"
      aria-label={t().whatToDownload}
      onchange={() => {
        // The result on screen belongs to the previous choice
        if (status === 'done') status = 'ready'
      }}
    >
      {#each [{ name: t().video, list: options.videos }, { name: t().audio, list: options.audios }] as group (group.name)}
        {#if group.list.length}
          <h3>{group.name}</h3>
          <div class="grid">
            {#each group.list as item (item.id)}
              <Quality option={item} bind:selected disabled={busy} />
            {/each}
          </div>
        {/if}
      {/each}
    </div>

    {#if option && mayNotPlay(option.choice)}
      <p class="note">{t().mayNotPlay}</p>
    {/if}
  {/if}
</main>

<footer>
  {#if video}<div class="messages">{@render messages()}</div>{/if}

  {#if status === 'downloading'}
    <p
      class="summary"
      role="progressbar"
      aria-label={t().progress}
      aria-valuenow={Math.round((fraction ?? 0) * 100)}
      aria-valuetext={t().progressOf(progress)}
    >
      {cancelling ? t().cancelling : t().progressOf(progress)}
    </p>
    <button type="button" bind:this={cancelButton} onclick={stop} disabled={cancelling}>
      {t().cancel}
    </button>
  {:else}
    <p class="summary" role="status">
      {#if status === 'done' && saved}
        <span title={saved.path}>
          {saved.alreadyExisted
            ? t().alreadyIn(t().folderName(folder))
            : t().savedIn(t().folderName(folder))}
        </span>
      {:else}
        <span title={folder?.path}>{t().savesIn(t().folderName(folder))}</span>
      {/if}
      <button type="button" class="quiet" onclick={changeFolder} disabled={busy}>
        {t().changeFolder}
      </button>
    </p>
    <button
      type="button"
      class={{ main: status !== 'done' }}
      bind:this={mainButton}
      onclick={start}
      disabled={!option || busy}
    >
      {t().download(option?.label ?? '')}
    </button>
    {#if status === 'done'}
      <button
        type="button"
        class="main"
        bind:this={folderButton}
        onclick={() => attempt(openFolder)}
      >
        {t().openFolder}
      </button>
    {/if}
  {/if}
</footer>

<style>
  main {
    /* So that nothing inside can make the whole window scroll */
    position: relative;
    flex: 1;
    overflow: auto;
    padding: 1.5rem 2rem;
  }

  header {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin-bottom: 0.75rem;
  }

  h1 {
    margin-right: auto;
    font-size: 1.4rem;
    line-height: 1;
  }

  form {
    display: flex;
    gap: 0.6rem;
  }

  form input {
    flex: 1;
    min-width: 0;
  }

  .top {
    margin: 1rem 0;
  }

  .top:has(p:not(:empty)) {
    min-height: 1.4rem;
  }

  .messages button {
    margin-top: 0.5rem;
  }

  .error {
    color: var(--error);
    font-weight: 500;
  }

  details {
    margin-top: 0.5rem;
  }

  pre {
    max-height: 8rem;
    margin: 0.25rem 0 0;
    overflow: auto;
    font-size: 0.8rem;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  h3 {
    margin: 1rem 0 0.5rem;
    font-size: 1rem;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 0.6rem;
  }

  .note {
    margin-top: 0.5rem;
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.6rem;
    padding: 0.9rem 2rem;
    border-top: 1px solid color-mix(in srgb, var(--line), transparent 60%);
    background: var(--surface);
  }

  footer .messages {
    flex-basis: 100%;
  }

  /* Nothing to say: take no space, but stay there so screen readers notice changes */
  footer .messages:not(:has(.error, [role='status']:not(:empty))) {
    position: absolute;
  }

  .summary {
    flex: 1;
    min-width: 11rem;
    font-variant-numeric: tabular-nums;
    overflow-wrap: anywhere;
  }

  .summary span {
    margin-right: 0.5rem;
  }

  .hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  @media (max-width: 560px), (max-height: 640px) {
    main {
      padding: 1rem 1.25rem;
    }

    header {
      margin-bottom: 0.5rem;
    }

    footer {
      padding: 0.75rem 1.25rem;
    }
  }
</style>
