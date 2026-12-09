import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

/**
 * Hand-written compiled-module fixtures for the widget browser tests. Each
 * fixture mimics what the host's vize pipeline emits for a template-only
 * SFC: an ES module with a default component importing bare `vue` (resolved
 * by the page importmap), plus its manifest and (empty) stylesheet.
 */
const followJs = `
import { h } from "vue";
export default {
  props: ["name", "username", "avatarUrl"],
  render() {
    return h("div", { class: "fixture-card" }, [h("p", this.name), h("p", "just followed!")]);
  },
};
`;

const giftJs = `
import { h } from "vue";
export default {
  props: ["name", "username", "avatarUrl", "gift", "count", "diamonds", "giftIconUrl", "streaking"],
  render() {
    return h("div", { class: "fixture-card" }, [
      h("p", this.name + " sent " + this.gift),
      h("span", "×" + this.count),
    ]);
  },
};
`;

const chatJs = `
import { h } from "vue";
export default {
  props: ["name", "username", "avatarUrl", "message", "emoteOnly", "emotes"],
  render() {
    const children = [h("p", this.name), h("p", this.message)];
    for (const emote of this.emotes ?? []) {
      children.push(h("img", { class: "chat-emote", src: emote.imageUrl, alt: "" }));
    }
    return h("div", { class: "fixture-card" }, children);
  },
};
`;

const shareJs = `
import { h } from "vue";
export default {
  props: ["name", "username", "avatarUrl"],
  render() {
    return h("div", { class: "fixture-card" }, [h("p", this.name), h("p", "shared the LIVE!")]);
  },
};
`;

const subscribeJs = `
import { h } from "vue";
export default {
  props: ["name", "username", "avatarUrl"],
  render() {
    return h("div", { class: "fixture-card" }, [h("p", this.name), h("p", "just subscribed!")]);
  },
};
`;

const rankingJs = `
import { h } from "vue";
export default {
  props: ["rows", "total", "paused"],
  render() {
    return h("section", { class: "fixture-card" }, [
      h("h2", "Ranking"),
      h("ol", (this.rows ?? []).map((row) => h("li", { key: row.rank }, [h("span", row.label), h("span", String(row.score))]))),
    ]);
  },
};
`;

interface Fixture {
  id: string;
  behavior: Record<string, unknown>;
  js: string;
}

// Scripted fixture: mimics a host-compiled <script setup> module —
// imports animejs through the page importmap and reacts to gateway
// events through the window bridge instead of behavior props.
const scriptedJs = `
import { h, ref } from "vue";
import { animate } from "animejs";
export default {
  props: ["name", "username", "avatarUrl"],
  setup(props) {
    const bonus = ref(2);
    animate({ v: 0 }, { v: 1, duration: 1 });
    if (window.__tiktools) {
      window.__tiktools.on("tiktok.gift", () => { bonus.value += 1; });
    }
    return () => h("div", { class: "fixture-card" }, [
      h("p", props.name),
      h("p", "bonus " + bonus.value),
    ]);
  },
};
`;

const FIXTURES: Fixture[] = [
  { id: 'fixture-follow', behavior: { type: 'alert', event: 'follow', visibleMs: 1200 }, js: followJs },
  { id: 'fixture-gift', behavior: { type: 'gift-combo', visibleMs: 1200, comboTimeoutMs: 8000, minDiamonds: 1 }, js: giftJs },
  { id: 'fixture-chat', behavior: { type: 'chat-list', limit: 6 }, js: chatJs },
  { id: 'fixture-share', behavior: { type: 'alert', event: 'share', visibleMs: 1500 }, js: shareJs },
  { id: 'fixture-subscribe', behavior: { type: 'alert', event: 'subscribe', visibleMs: 1500 }, js: subscribeJs },
  { id: 'fixture-ranking', behavior: { type: 'ranking', rankingId: 'preview' }, js: rankingJs },
  { id: 'fixture-scripted', behavior: { type: 'alert', event: 'follow', visibleMs: 60000 }, js: scriptedJs },
];

export async function writeWidgetFixtures(documentsDir: string): Promise<void> {
  await mkdir(documentsDir, { recursive: true });
  for (const fixture of FIXTURES) {
    const manifest = { id: fixture.id, behavior: fixture.behavior, js: `${fixture.id}.js`, css: `${fixture.id}.css` };
    await writeFile(join(documentsDir, `${fixture.id}.json`), JSON.stringify(manifest), 'utf8');
    await writeFile(join(documentsDir, `${fixture.id}.js`), fixture.js, 'utf8');
    await writeFile(join(documentsDir, `${fixture.id}.css`), '.fixture-card { color: #ffffff; }\n', 'utf8');
  }
}
