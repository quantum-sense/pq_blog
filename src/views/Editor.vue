<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { wasmGenerateKeypair, wasmEncryptPost } from "../crypto";

// ------------------------------------------------------------- keypair state
// Persisted in localStorage as a convenience for the site owner.
const publicKey = ref(localStorage.getItem("xwing_pk") ?? "");
const secretKey = ref(localStorage.getItem("xwing_sk") ?? "");
const keyStatus = ref("");

function generateKeypair() {
    keyStatus.value = "working…";
    wasmGenerateKeypair()
        .then((kp) => {
            publicKey.value = kp.public_key;
            secretKey.value = kp.secret_key;
            localStorage.setItem("xwing_pk", kp.public_key);
            localStorage.setItem("xwing_sk", kp.secret_key);
            keyStatus.value =
                "new X-Wing keypair generated (saved to localStorage)";
        })
        .catch((e) => {
            keyStatus.value = `error: ${e}`;
        });
}

// async function copy(text) {
//     try {
//         await navigator.clipboard.writeText(text);
//         keyStatus.value = "copied to clipboard";
//     } catch {
//         keyStatus.value = "clipboard blocked - select and copy manually";
//     }
// }

// --------------------------------------------------------------- post editor
const title = ref("");
const summary = ref("");
const date = ref(new Date().toISOString().slice(0, 10));
const markdown = ref("# Hello world\n\nPost quantum cryptography is fun");
const postStatus = ref("");

const slug = computed(
    () =>
        title.value
            .toLowerCase()
            .replace(/[^a-z0-9]+/g, "-")
            .replace(/^-+|-+$/g, "") || "post",
);
const binName = computed(() => `${slug.value}.bin`);

function download(
    name: string,
    bytes: string | Uint8Array,
    type = "application/octet-stream",
) {
    //@ts-ignore
    const blob = bytes instanceof Blob ? bytes : new Blob([bytes], { type });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = name;
    a.click();
    URL.revokeObjectURL(a.href);
}

function payloadJson() {
    return JSON.stringify({
        title: title.value,
        date: date.value,
        markdown: markdown.value,
    });
}

async function encryptAndDownload() {
    postStatus.value = "encrypting…";
    try {
        if (!publicKey.value)
            throw new Error("no public key — generate a keypair first");
        if (!title.value.trim()) throw new Error("title is empty");
        const bytes = await wasmEncryptPost(publicKey.value, payloadJson());
        download(binName.value, bytes);
        postStatus.value = `encrypted & downloaded ${binName.value} (${bytes.length} bytes)`;
    } catch (e) {
        postStatus.value = `error: ${e}`;
    }
}

// ------------------------------------------------------------ index (JSON)
const INDEX_TEMPLATE = JSON.stringify(
    [{ summary: "what the post is about", url: "hello-world.bin" }],
    null,
    2,
);
const indexJson = ref(localStorage.getItem("xwing_index") ?? `[]`);
const indexStatus = ref("");
const indexParsed = computed(() => {
    try {
        const arr = JSON.parse(indexJson.value);
        if (!Array.isArray(arr)) return null;
        return arr;
    } catch {
        return null;
    }
});

function saveIndex() {
    if (!indexParsed.value) {
        indexStatus.value = "invalid JSON (must be an array)";
        return;
    }
    localStorage.setItem("xwing_index", indexJson.value);
    indexStatus.value = "index saved to localStorage";
}

async function addCurrentPostToIndex() {
    if (!indexParsed.value) {
        indexStatus.value = "fix the index JSON first";
        return;
    }
    if (!summary.value.trim()) {
        postStatus.value = "summary is empty";
        return;
    }
    const arr = indexParsed.value;
    arr.push({ summary: summary.value.trim(), url: binName.value });
    indexJson.value = JSON.stringify(arr, null, 2);
    localStorage.setItem("xwing_index", indexJson.value);
    indexStatus.value = `added "${summary.value.trim()}" → ${binName.value}`;
}

function downloadIndex() {
    if (!indexParsed.value) {
        indexStatus.value = "invalid JSON (must be an array)";
        return;
    }
    download("posts.json", indexJson.value, "application/json");
    indexStatus.value = "✓ downloaded posts.json";
}

onMounted(() => {
    // Show a friendlier template for first-time visitors.
    if (!localStorage.getItem("xwing_index") && indexJson.value === "[]") {
        indexJson.value = INDEX_TEMPLATE;
        localStorage.setItem("xwing_index", INDEX_TEMPLATE);
    }
    if (!publicKey.value) {
        keyStatus.value = 'no keypair yet — click "Generate X-Wing keypair"';
    }
});
</script>

<template>
    <section class="editor-section">
        <h2>X-Wing keypair</h2>
        <button @click="generateKeypair">Generate keypair</button>
        <!-- <button v-if="publicKey" class="secondary" @click="copy(publicKey)">
      Copy public key
    </button> -->
        <label>Public key (encrypts posts, 1216 bytes)</label>
        <div class="key-display">{{ publicKey || "—" }}</div>
        <details style="margin-top: 0.75rem">
            <summary
                class="mono"
                style="color: var(--text-dim); cursor: pointer"
            >
                secret key (4864 hex chars)
            </summary>
            <div class="key-display" style="margin-top: 0.5rem">
                {{ secretKey || "—" }}
            </div>
        </details>
        <p class="ok-msg">{{ keyStatus }}</p>
    </section>

    <section class="editor-section">
        <h2>Write a post</h2>
        <label>Title</label>
        <input v-model="title" placeholder="Hello, post-quantum world haha" />
        <label>Summary (public)</label>
        <input v-model="summary" placeholder="Why do I love wasting energy" />
        <label>Date</label>
        <input v-model="date" />
        <label>Markdown</label>
        <textarea v-model="markdown" class="code"></textarea>
        <button @click="encryptAndDownload">
            Encrypt &amp; download {{ binName }}
        </button>
        <button class="secondary" @click="addCurrentPostToIndex">
            Add to index ({{ binName }})
        </button>
        <p class="ok-msg">{{ postStatus }}</p>
    </section>

    <section class="editor-section">
        <h2>Index JSON (posts.json)</h2>
        <textarea
            v-model="indexJson"
            class="code"
            style="min-height: 12rem"
        ></textarea>
        <div>
            <button @click="saveIndex">Save to localStorage</button>
            <button class="secondary" @click="downloadIndex">
                Download posts.json
            </button>
            <button class="secondary" @click="indexJson = INDEX_TEMPLATE">
                Reset template
            </button>
        </div>
        <p
            :class="indexParsed ? 'ok-msg' : 'error-box'"
            v-if="indexStatus || !indexParsed"
        >
            {{
                indexParsed
                    ? indexStatus
                    : "✗ invalid JSON (must be an array of { summary, url })"
            }}
        </p>
    </section>
</template>
