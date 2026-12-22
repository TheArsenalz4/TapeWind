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
  import { defaultOption, mayNotPlay, toOptions } from './lib/options'
  import Reel from './lib/Reel.svelte'
  import Tape from './lib/Tape.svelte'
  import { errorText, folderName, formatDuration, progressText, updateText } from './lib/text'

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
    ;(mainButton ?? linkField)?.focus()
  }
</script>

<main>
  <header>
    <Reel spinning={status === 'downloading'} />
    <h1>Tapewind</h1>
  </header>

  <form onsubmit={search}>
    <label for="link">Pega un link de YouTube</label>
    <div class="field">
      <!-- svelte-ignore a11y_autofocus -->
      <input
        id="link"
        bind:this={linkField}
        type="text"
        inputmode="url"
        autocomplete="off"
        spellcheck="false"
        autofocus
        bind:value={link}
        onpaste={pasted}
        readonly={busy}
      />
      <button type="submit" disabled={busy || !link.trim()}>Buscar</button>
    </div>
  </form>

  <p class="status" role="status">
    {#if status === 'searching'}Buscando el video{:else if updating}Actualizando el motor{:else}{notice}{/if}
  </p>

  {#if video}
    <section class="video" aria-label="Video encontrado">
      {#if video.thumbnail}<img src={video.thumbnail} alt="" />{/if}
      <div>
        <h2>{video.title}</h2>
        {#if video.duration}<p>{formatDuration(video.duration)}</p>{/if}
      </div>
    </section>

    <div role="radiogroup" aria-label="Qué descargar">
      {#each [{ name: 'Video MP4', list: options.videos }, { name: 'Solo audio', list: options.audios }] as group (group.name)}
        {#if group.list.length}
          <h3>{group.name}</h3>
          {#each group.list as item (item.id)}
            <Tape
              option={item}
              bind:selected
              disabled={busy}
              progress={item.id === selected ? fraction : null}
            />
          {/each}
        {/if}
      {/each}
    </div>

    {#if option && mayNotPlay(option.choice)}
      <p class="note">Puede que QuickTime no lo abra. Usa VLC si no se reproduce</p>
    {/if}

    <footer>
      {#if status === 'downloading'}
        <p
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
        <p>
          <!-- Once saved, the message below says it -->
          {#if status !== 'done'}<span title={folder?.path}>Se guarda en {folderName(folder)}</span>{/if}
          <button type="button" class="quiet" onclick={changeFolder} disabled={busy}>
            Cambiar carpeta
          </button>
        </p>
        <button
          type="button"
          class="main"
          bind:this={mainButton}
          onclick={start}
          disabled={!option || busy}
        >
          Descargar {option?.label ?? ''}
        </button>
      {/if}
    </footer>
  {/if}

  <div role="status" class="result">
    {#if status === 'done' && saved}
      <p title={saved.path}>
        {saved.alreadyExisted ? 'Ese archivo ya estaba en' : 'Guardado en'}
        {folderName(folder)}
      </p>
      <button type="button" bind:this={folderButton} onclick={() => attempt(openFolder)}>
        Abrir carpeta
      </button>
    {/if}
  </div>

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
</main>

<style>
  main {
    max-width: 44rem;
    padding: 1.5rem 2rem;
  }

  header {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    margin-bottom: 1.25rem;
  }

  [role='alert'] button {
    margin-top: 0.75rem;
  }

  .field {
    display: flex;
    gap: 0.5rem;
    margin-top: 0.4rem;
  }

  .field input {
    flex: 1;
    min-width: 0;
  }

  .status {
    margin-top: 0.6rem;
  }

  .video {
    display: flex;
    gap: 1rem;
    align-items: center;
    margin-top: 1rem;
  }

  .video img {
    width: 8rem;
    aspect-ratio: 16 / 9;
    object-fit: cover;
    background: var(--tape-idle);
  }

  h3 {
    margin: 1rem 0 0.25rem;
  }

  footer,
  .result {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    margin-top: 1rem;
    font-variant-numeric: tabular-nums;
  }

  .error {
    font-weight: 500;
  }

  .error,
  .note {
    margin-top: 1rem;
  }

  pre {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font-size: 0.8rem;
  }
</style>
