<script lang="ts">
  /*
   * Bemo Downloader brand mark. "lockup" is the full logo with the name
   * (sidebar expanded, Home); "mark" is the B symbol only (collapsed sidebar,
   * About). Both assets are transparent PNGs, shipped at 2x.
   */
  let {
    variant = "lockup",
    alt = "Bemo Downloader",
    width,
    height,
    class: className = "",
  }: {
    variant?: "lockup" | "mark";
    alt?: string;
    width?: number;
    height?: number;
    class?: string;
  } = $props();

  const src = $derived(variant === "mark" ? "/brand/bemo-mark.png" : "/brand/bemo-downloader-logo.png");
</script>

<img
  {src}
  {alt}
  class="bemo-brand bemo-brand--{variant} {className}"
  width={width}
  height={height}
  draggable="false"
  decoding="async"
/>

<style>
  .bemo-brand {
    display: block;
    height: auto;
    max-width: 100%;
    user-select: none;
    -webkit-user-drag: none;
  }

  /* Backing for contrast: the chrome lettering needs a soft lift on light
     themes and a faint cyan glow on dark themes. */
  :global(:root:not([data-theme="light"])) .bemo-brand {
    filter: drop-shadow(0 0 10px rgba(0, 200, 240, 0.28));
  }

  :global(:root[data-theme="light"]) .bemo-brand {
    filter:
      drop-shadow(0 1px 1.5px rgba(8, 40, 90, 0.28))
      drop-shadow(0 0 9px rgba(0, 112, 208, 0.16));
  }
</style>
