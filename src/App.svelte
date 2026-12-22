<script lang="ts">
  import { tick } from 'svelte'
  import {
    analyze,
    cancel,
    chooseFolder,
    currentFolder,
    download,
    openFolder,
    toEngineError,
    updateEngine,
    type Analysis,
    type EngineError,
    type Folder,
    type Progress,
    type Saved,
  } from './lib/engine'
  import Cassette from './lib/Cassette.svelte'
  import { defaultOption, mayNotPlay, toOptions } from './lib/options'
  import Quality from './lib/Quality.svelte'
  import ThemePicker from './lib/ThemePicker.svelte'
  import { errorText, folderName, formatSize, progressText, updateText } from './lib/text'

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
  let notice = $state('')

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
    if (status === 'done') return 'Listo'
    if (status !== 'downloading') return formatSize(option.size)
    if (progress?.stage === 'downloading' && progress.total === null) {
      return formatSize(progress.downloaded)
    }
    return `${Math.floor((fraction ?? 0) * 100)} %`
  })

  currentFolder().then((current) => (folder = current))

  async function search(event?: Event) {
    event?.preventDefault()
    if (busy) return
    status = 'searching'
    error = null
    notice = ''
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
    notice = ''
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
      folder = await chooseFolder()
      // "Saved in" refers to the previous folder
      if (status === 'done') status = 'ready'
    })

  async function update() {
    if (busy) return
    updating = true
    notice = ''
    await attempt(async () => {
      notice = updateText(await updateEngine())
    })
    updating = false
    // The button was in the error message, which is gone
    await tick()
    ;(video ? mainButton : linkField)?.focus()
  }
</script>

{#snippet messages()}
  <p role="status">
    {#if status === 'searching'}Buscando el video{:else if updating}Actualizando el motor{:else}{notice}{/if}
  </p>
  <div role="alert">
    {#if error && errorText(error)}
      <p class="error">{errorText(error)}</p>
      <!-- YouTube changes often, and an old yt-dlp can fail in ways we do not recognize -->
      {#if error.kind === 'rejected' || error.kind === 'unexpected'}
        <button type="button" onclick={update} disabled={busy}>Actualizar motor</button>
      {/if}
      {#if error.kind === 'unexpected'}
        <details>
          <summary>Ver detalle</summary>
          <pre>{error.detail}</pre>
        </details>
      {/if}
    {/if}
  </div>
{/snippet}

<main>
  <header>
    <h1>Tapewind</h1>
    <ThemePicker />
  </header>

  <form onsubmit={search}>
    <label class="hidden" for="link">Pega un link de YouTube</label>
    <!-- svelte-ignore a11y_autofocus -->
    <input
      id="link"
      bind:this={linkField}
      type="text"
      inputmode="url"
      placeholder="Pega un link de YouTube"
      autocomplete="off"
      spellcheck="false"
      autofocus
      bind:value={link}
      onpaste={pasted}
      readonly={busy}
    />
    <button type="submit" disabled={busy || !link.trim()}>Buscar</button>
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
      aria-label="Qué descargar"
      onchange={() => {
        // The result on screen belongs to the previous choice
        if (status === 'done') status = 'ready'
      }}
    >
      {#each [{ name: 'Video MP4', list: options.videos }, { name: 'Solo audio', list: options.audios }] as group (group.name)}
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
      <p class="note">Puede que QuickTime no lo abra. Usa VLC si no se reproduce</p>
    {/if}
  {/if}
</main>

<footer>
  {#if video}<div class="messages">{@render messages()}</div>{/if}

  {#if status === 'downloading'}
    <p
      class="summary"
      role="progressbar"
      aria-label="Descarga"
      aria-valuenow={Math.round((fraction ?? 0) * 100)}
      aria-valuetext={progressText(progress)}
    >
      {cancelling ? 'Cancelando' : progressText(progress)}
    </p>
    <button type="button" bind:this={cancelButton} onclick={stop} disabled={cancelling}>
      Cancelar
    </button>
  {:else}
    <p class="summary" role="status">
      {#if status === 'done' && saved}
        <span title={saved.path}>
          {saved.alreadyExisted ? 'Ese archivo ya estaba en' : 'Guardado en'}
          {folderName(folder)}
        </span>
      {:else}
        <span title={folder?.path}>Se guarda en {folderName(folder)}</span>
      {/if}
      <button type="button" class="quiet" onclick={changeFolder} disabled={busy}>
        Cambiar carpeta
      </button>
    </p>
    <button
      type="button"
      class={{ main: status !== 'done' }}
      bind:this={mainButton}
      onclick={start}
      disabled={!option || busy}
    >
      Descargar {option?.label ?? ''}
    </button>
    {#if status === 'done'}
      <button
        type="button"
        class="main"
        bind:this={folderButton}
        onclick={() => attempt(openFolder)}
      >
        Abrir carpeta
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
    justify-content: space-between;
    margin-bottom: 0.75rem;
  }

  h1 {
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
    margin-top: 0.75rem;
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
