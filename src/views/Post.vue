<script setup lang="ts">
import { ref, onMounted, watch } from "vue";
import { marked } from "marked";
import DOMPurify from "dompurify";
import { INDEX_URL, SECRET_KEY_HEX } from "../config";
import { wasmDecryptPost } from "../crypto";
import { cacheGet, cachePut } from "../idb";

const props = defineProps({ id: { type: String, required: true } });

const state = ref("loading"); // loading | done | error
const error = ref("");
const title = ref("");
const date = ref("");
const html = ref("");
const wasCached = ref(false);

const index = ref([]);

async function loadIndex() {
    const res = await fetch(INDEX_URL);
    if (!res.ok) throw new Error(`${INDEX_URL} → HTTP ${res.status}`);
    return res.json();
}

async function renderPayload(plaintext: string, cached: boolean) {
    // The editor wraps every post as { title, date, markdown } JSON.
    let doc;
    try {
        doc = JSON.parse(plaintext);
    } catch {
        // Fallback: treat the whole payload as raw markdown.
        doc = { title: null, date: null, markdown: plaintext };
    }
    title.value =
        doc.title ??
        (index.value[Number(props.id)] as { summary?: string })?.summary ??
        "untitled";
    date.value = doc.date ?? "";
    let md = doc.markdown ?? "";
    // Avoid a double H1 when the markdown repeats the wrapper title.
    const h1 = md.match(/^#\s+(.+)\r?\n?/);
    if (h1 && h1[1].trim() === title.value) md = md.slice(h1[0].length);
    html.value = DOMPurify.sanitize(
        marked.parse(md, { gfm: true, breaks: true }) as string,
    );
    wasCached.value = cached;
    state.value = "done";
}

async function load() {
    state.value = "loading";
    error.value = "";
    const i = Number(props.id);
    try {
        index.value = await loadIndex();
        const url = (index.value[i] as { url?: string })?.url;
        if (!url) throw new Error(`index entry #${i} has no url`);

        // 1. IndexedDB cache first — instant on repeat visits.
        const hit = await cacheGet(url);
        if (hit?.plaintext) {
            await renderPayload(hit.plaintext, true);
            return;
        }

        // 2. Fetch the binary container and decrypt it with X-Wing.
        if (!SECRET_KEY_HEX) {
            throw new Error(
                "SECRET_KEY_HEX is empty — generate a keypair in #/editor and paste the secret key into src/config.js.",
            );
        }
        const res = await fetch(url);
        if (!res.ok) throw new Error(`${url} → HTTP ${res.status}`);
        const bytes = new Uint8Array(await res.arrayBuffer());
        const plaintext = await wasmDecryptPost(SECRET_KEY_HEX, bytes);
        await cachePut({ url, plaintext });
        await renderPayload(plaintext, false);
    } catch (e) {
        error.value = (e as Error).message ?? String(e);
        state.value = "error";
    }
}

onMounted(load);
watch(() => props.id, load);
</script>

<template>
    <div v-if="state === 'loading'" class="spinner">
        just a moment, decrypting this blog post
    </div>

    <div v-else-if="state === 'error'" class="error-box">
        could not decrypt post #{{ id }}: {{ error }}
        <div style="margin-top: 0.75rem">
            <RouterLink to="/">← back</RouterLink>
        </div>
    </div>

    <article v-else class="post">
        <h1>{{ title }}</h1>
        <p class="post-meta">
            <span v-if="date">{{ date }} · </span>
            <span v-if="wasCached">loaded from cache</span>
            <span v-else>decrypted just now</span>
        </p>
        <div v-html="html"></div>
        <p style="margin-top: 2.5rem">
            <RouterLink to="/"><- back to the index</RouterLink>
        </p>
    </article>
</template>
