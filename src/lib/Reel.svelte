<script lang="ts">
  let { spinning }: { spinning: boolean } = $props()
</script>

<svg class={{ spinning }} viewBox="0 0 32 32" width="32" height="32" aria-hidden="true">
  <circle cx="16" cy="16" r="14.5" />
  <circle cx="16" cy="16" r="5" />
  <path d="M16 11V5M20.3 18.5l5.2 3M11.7 18.5l-5.2 3" />
</svg>

<style>
  svg {
    fill: none;
    stroke: var(--ink);
    stroke-width: 2;
  }

  .spinning {
    animation: spin 2.4s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(1turn);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .spinning {
      animation: none;
    }
  }
</style>
