<script lang="ts">
  import type { PadKind, PadState } from "../types";
  import { PART_IDS, type PartId } from "./ids";
  import { partView } from "./view";
  import { inputInfo, PART_INPUT } from "../history";
  import xbox from "./xbox.svg?raw";
  import ps4 from "./ps4.svg?raw";
  import ps5 from "./ps5.svg?raw";
  import generic from "./generic.svg?raw";

  let { kind, state, raw }: { kind: PadKind; state: PadState; raw?: PadState } = $props();

  const ART: Record<PadKind, string> = { xbox, ps4, ps5, generic };
  /** Stick'in çizimde gidebileceği en büyük mesafe, viewBox birimi. */
  const TRAVEL: Record<PadKind, number> = { xbox: 30, ps4: 38, ps5: 28, generic: 30 };

  let host: HTMLDivElement;
  let parts = new Map<PartId, SVGGElement>();
  let ghosts = new Map<PartId, SVGCircleElement>();

  $effect(() => {
    host.innerHTML = ART[kind];
    parts = new Map(PART_IDS.map((id) => [id, host.querySelector<SVGGElement>(`[id="${id}"]`)!]));
    ghosts = new Map(
      (["stick-l", "stick-r"] as const).map((id) => {
        const part = parts.get(id)!;
        const box = part.getBBox();
        const dot = document.createElementNS("http://www.w3.org/2000/svg", "circle");
        dot.setAttribute("cx", String(box.x + box.width / 2));
        dot.setAttribute("cy", String(box.y + box.height / 2));
        dot.setAttribute("r", String(box.width / 10));
        dot.setAttribute("class", "ghost");
        part.after(dot);
        return [id, dot];
      }),
    );
  });

  $effect(() => {
    const travel = TRAVEL[kind];
    for (const [id, el] of parts) {
      el.style.setProperty("--c", inputInfo(PART_INPUT[id]!, kind).color);
      const v = partView(state, id);
      el.style.setProperty("--level", `${Math.round(v.level * 100)}%`);
      el.classList.toggle("active", v.level > 0.5);
      if (id === "stick-l" || id === "stick-r") {
        el.setAttribute("transform", `translate(${v.dx * travel} ${v.dy * travel})`);
      }
    }
    for (const [id, dot] of ghosts) {
      const v = partView(raw ?? state, id);
      dot.style.display = raw ? "" : "none";
      dot.setAttribute("transform", `translate(${v.dx * travel} ${v.dy * travel})`);
    }
  });
</script>

<div class="pad" bind:this={host} role="img" aria-label={kind}></div>

<style>
  .pad {
    width: 100%;
    height: 100%;
    min-height: 0;
  }
  .pad :global(svg) {
    width: 100%;
    height: 100%;
    display: block;
  }
  .pad :global(.line),
  .pad :global([stroke]) {
    stroke: var(--pad-line);
  }
  /* Çizimlerdeki sınıfsız sabit renkler de temaya uysun. */
  .pad :global([fill="#e7e9ee"]) {
    fill: var(--pad-line);
  }
  .pad :global(.ink) {
    fill: var(--pad-line);
  }
  .pad :global(.area) {
    fill: var(--pad-fill);
  }
  .pad :global(.part .area) {
    fill: color-mix(in srgb, var(--c, var(--accent)) var(--level, 0%), var(--pad-fill));
  }
  .pad :global(.overlay .area) {
    fill: color-mix(in srgb, var(--c, var(--accent)) var(--level, 0%), transparent);
  }
  .pad :global(.part > .ink:only-child) {
    fill: color-mix(in srgb, var(--c, var(--accent)) var(--level, 0%), var(--pad-line));
  }
  .pad :global(.active .glyph) {
    fill: var(--on-accent);
    stroke: var(--on-accent);
  }
  .pad :global(.ghost) {
    fill: var(--warn);
    stroke: none;
    pointer-events: none;
  }
</style>
