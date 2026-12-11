<script lang="ts">
  import { app, call } from "#lib/app.svelte.js";

  const WHEEL_STEP = 50;
  const FOLLOW_AGAIN_MS = 3000;

  const lines: HTMLButtonElement[] = $state([]);
  let viewportHeight = $state(0);
  let viewportWidth = $state(0);
  let scrolledLines = $state(0);
  let scrolled = 0;
  let lastScroll = 0;

  const playing = $derived(app.current ?? 0);
  const center = $derived(playing + scrolledLines);
  const offset = $derived.by(() => {
    void viewportWidth;
    const line = lines[center];
    if (!line) {
      return 0;
    }
    return viewportHeight / 2 - (line.offsetTop + line.offsetHeight / 2);
  });

  $effect(() => {
    void app.current;
    if (performance.now() - lastScroll > FOLLOW_AGAIN_MS) {
      scrolledLines = 0;
    }
  });

  function onWheel(event: WheelEvent) {
    scrolled += event.deltaY;
    if (Math.abs(scrolled) < WHEEL_STEP) {
      return;
    }
    const step = scrolled > 0 ? 1 : -1;
    scrolled = 0;
    lastScroll = performance.now();
    const last = app.lyrics.lines.length - 1;
    scrolledLines = Math.min(Math.max(scrolledLines + step, -playing), last - playing);
  }

  function seekTo(index: number, seconds: number) {
    app.current = index;
    app.seconds = seconds;
    scrolledLines = 0;
    call("seek_to", { seconds });
  }
</script>

<section>
  {#if app.lyrics.lines.length === 0}
    <p class="hint">Add the lyrics in the Text tab first.</p>
  {:else}
     <div
      class="viewport"
      bind:clientHeight={viewportHeight}
      bind:clientWidth={viewportWidth}
      onwheel={onWheel}
    >
      <div class="column" style:transform="translateY({offset}px)">
        {#each app.lyrics.lines as line, index}
          {@const distance = Math.min(Math.abs(index - center), 4)}
          <button
            class="line distance-{distance}"
            class:current={index === app.current}
            class:break={line.text === ""}
            bind:this={lines[index]}
            disabled={line.seconds === null}
            onclick={() => {
              if (line.seconds !== null) {
                seekTo(index, line.seconds);
              }
            }}
          >
            {line.text === "" ? "♪" : line.text}
          </button>
        {/each}
      </div>
    </div>
      <p class="hint">Plays the lyrics the way a player will show the LRC file. Scroll to look around, click a line to jump to it.</p>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    min-height: 0;
    padding: 0 40px 12px;
    text-align: center;
  }

  .hint {
    margin: 0;
    color: var(--muted);
    font-size: 12px;
  }

  .viewport {
    position: relative;
    flex: 1;
    width: 100%;
    min-height: 0;
    overflow: hidden;
  }

  .viewport::before,
  .viewport::after {
    content: "";
    position: absolute;
    right: 0;
    left: 0;
    z-index: 1;
    height: 22%;
    pointer-events: none;
  }

  .viewport::before {
    top: 0;
    background: linear-gradient(var(--background), transparent);
  }

  .viewport::after {
    bottom: 0;
    background: linear-gradient(transparent, var(--background));
  }

  .column {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    transition: transform 0.45s cubic-bezier(0.2, 0.7, 0.2, 1);
    will-change: transform;
  }

  .line {
    max-width: 100%;
    padding: 2px 8px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--faint);
    font-size: 36px;
    font-weight: 600;
    line-height: 1.25;
    white-space: normal;
    transform: scale(0.58);
    opacity: 0.45;
    transition:
      transform 0.45s cubic-bezier(0.2, 0.7, 0.2, 1),
      opacity 0.45s,
      color 0.45s;
  }

  .line:disabled {
    cursor: default;
  }

  .distance-0,
  .distance-1 {
    color: var(--muted);
    transform: scale(0.68);
    opacity: 0.9;
  }

  .distance-2 {
    opacity: 0.75;
  }

  .distance-3 {
    opacity: 0.55;
  }

  .line.current {
    color: var(--accent);
    font-weight: 700;
    transform: scale(1);
    opacity: 1;
  }

  .line.break {
    font-weight: 400;
  }

  @media (prefers-reduced-motion: reduce) {
    .column,
    .line {
      transition: none;
    }
  }
</style>