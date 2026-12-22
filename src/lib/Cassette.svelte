<script lang="ts">
  import { prefersReducedMotion, Tween } from 'svelte/motion'
  import type { Analysis } from './engine'
  import { reelRadius } from './options'
  import { formatDuration } from './text'

  interface Props {
    video: Analysis | null
    /** How much tape there is in total, from 0 to 1 */
    tape: number
    /** How much of it has passed to the right reel, from 0 to 1 */
    done: number
    spinning: boolean
    title: string
    subtitle: string
  }
  let { video, tape, done, spinning, title, subtitle }: Props = $props()

  const LEFT = 186
  const RIGHT = 486
  const MIDDLE = 56
  const TEETH = [0, 60, 120, 180, 240, 300]

  const duration = $derived(prefersReducedMotion.current ? 0 : 220)
  const left = Tween.of(() => tape * (1 - done), { duration: () => duration })
  const right = Tween.of(() => tape * done, { duration: () => duration })
  const leftRadius = $derived(reelRadius(left.current))
  const rightRadius = $derived(reelRadius(right.current))
</script>

{#snippet reel(x: number, radius: number)}
  <g transform="translate({x} {MIDDLE})">
    {#if tape}<circle class="tape" r={radius} />{/if}
    <g class={{ spinning }}>
      <circle class="hub" r="19" />
      <circle class="hole" r="15" />
      {#each TEETH as angle (angle)}
        <path class="tooth" d="M0-15v5" transform="rotate({angle})" />
      {/each}
    </g>
  </g>
{/snippet}

<div class="cassette">
  <section class="label" aria-label="Video encontrado">
    {#if video}
      {#if video.thumbnail}<img src={video.thumbnail} alt="" />{/if}
      <div>
        <h2 title={video.title}>{video.title}</h2>
        {#if video.duration}<p>{formatDuration(video.duration)}</p>{/if}
      </div>
    {:else}
      <p>Aquí aparecerá tu video</p>
    {/if}
  </section>

  <!-- The same information is in the buttons and in the bar below, as text -->
  <div class="window" aria-hidden="true">
    <svg viewBox="0 0 672 112">
      {#if tape}
        <path
          class="strand"
          d="M{LEFT} {MIDDLE + leftRadius - 1.5}L{RIGHT} {MIDDLE + rightRadius - 1.5}"
        />
      {/if}
      {@render reel(LEFT, leftRadius)}
      {@render reel(RIGHT, rightRadius)}
    </svg>
    <div class="center">
      <strong>{title}</strong>
      <span>{subtitle}</span>
    </div>
  </div>
  <div class="foot"></div>
</div>

<style>
  .cassette {
    padding: 1rem 1rem 0;
    border-radius: 20px;
    background: var(--case);
    overflow: hidden;
  }

  .label {
    display: flex;
    align-items: center;
    gap: 0.9rem;
    box-sizing: border-box;
    height: 6rem;
    padding: 0.75rem;
    border-bottom: 8px solid var(--stripe);
    border-radius: 8px;
    background: var(--surface);
  }

  .label p {
    color: var(--ink-soft);
  }

  .label img {
    flex: none;
    height: 4rem;
    aspect-ratio: 16 / 9;
    object-fit: cover;
    border-radius: 4px;
    background: var(--window);
  }

  h2 {
    display: -webkit-box;
    overflow: hidden;
    font-size: 1.2rem;
    line-height: 1.25;
    overflow-wrap: anywhere;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }

  .window {
    position: relative;
    margin-top: 0.75rem;
    border-radius: 10px;
    background: var(--window);
  }

  svg {
    display: block;
    width: 100%;
    height: 7rem;
  }

  .tape {
    fill: var(--tape);
  }

  .strand {
    stroke: var(--tape);
    stroke-width: 3;
  }

  .hub {
    fill: var(--hub);
  }

  .hole {
    fill: var(--window);
  }

  .tooth {
    stroke: var(--hub);
    stroke-width: 5;
    stroke-linecap: round;
  }

  .spinning {
    animation: spin 2.4s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(-1turn);
    }
  }

  .center {
    position: absolute;
    inset: 0;
    display: grid;
    place-content: center;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }

  .center strong {
    font-size: 1.875rem;
    font-weight: 500;
    line-height: 1.1;
  }

  .center span {
    color: var(--ink-soft);
  }

  .foot {
    width: 46%;
    height: 20px;
    margin: 0.75rem auto 0;
    background: color-mix(in srgb, var(--case), black 22%);
    clip-path: polygon(5% 0, 95% 0, 100% 100%, 0 100%);
  }

  @media (max-width: 560px), (max-height: 640px) {
    .cassette {
      padding: 0.6rem;
      border-radius: 16px;
    }

    .label {
      height: 4.4rem;
      padding: 0.5rem 0.6rem;
      border-bottom-width: 6px;
    }

    .label img {
      height: 2.6rem;
    }

    h2 {
      font-size: 1rem;
    }

    .window {
      margin-top: 0.5rem;
    }

    svg {
      height: 4.75rem;
    }

    .center strong {
      font-size: 1.25rem;
    }

    /* The tape would cross the second line, and its text is also in the buttons */
    .center span,
    .foot {
      display: none;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .spinning {
      animation: none;
    }
  }
</style>
