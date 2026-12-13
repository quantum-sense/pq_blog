<script setup lang="ts">
import { ref, onMounted, type Ref } from 'vue'
import { INDEX_URL } from '../config'

// Cat placeholder — replace the src below with your own photo URL.
const avatarUrl = ref(
  'data:image/svg+xml;utf8,' +
    encodeURIComponent(
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
  <rect width="100" height="100" rx="50" fill="#161b22"/>
  <polygon points="25,38 30,20 42,32" fill="#8b949e"/>
  <polygon points="75,38 70,20 58,32" fill="#8b949e"/>
  <circle cx="50" cy="55" r="28" fill="#8b949e"/>
  <circle cx="41" cy="50" r="3.5" fill="#0d1117"/>
  <circle cx="59" cy="50" r="3.5" fill="#0d1117"/>
  <polygon points="50,57 46,62 54,62" fill="#0d1117"/>
  <g stroke="#0d1117" stroke-width="1.5">
    <line x1="34" y1="60" x2="44" y2="59"/>
    <line x1="34" y1="64" x2="44" y2="63"/>
    <line x1="66" y1="60" x2="56" y2="59"/>
    <line x1="66" y1="64" x2="56" y2="63"/>
  </g>
</svg>`
    )
)

const posts:Ref<null | {summary:string}[]> = ref(null) // null = loading, [] = empty, else list
const error = ref('')

onMounted(async () => {
  try {
    const res = await fetch(INDEX_URL)
    if (!res.ok) throw new Error(`${INDEX_URL} → HTTP ${res.status}`)
    const data = await res.json()
    posts.value = data
  } catch (e) {
    error.value = `Could not load the post index (${(e as Error).message}). Publish a posts.json at ${INDEX_URL} — the editor at #/editor makes one.`
  }
})
</script>

<template>
  <header class="site">
    <!-- Replace this src with your photo URL -->
    <img class="avatar" :src="avatarUrl" alt="avatar: a cat placeholder" />
    <div>
      <h1 class="name">';EXEC xp_cmdshell 'echo <u>quantum_sense</u> > C:\IOC.txt';--</h1>
      <p class="bio">
        cybersecurity researcher and developer, having fun for now
      </p>
    </div>
  </header>

  <div class="crypto-note">
    click on a page and give it a second to decrypt. It'll then be cached
  </div>

  <main>
    <p v-if="error" class="error-box">{{ error }}</p>

    <p v-else-if="posts === null" class="spinner">fetching the index…</p>

    <p v-else-if="posts.length === 0" class="mono" style="color: var(--text-dim)">
      no posts yet.
    </p>

    <ul v-else class="post-list">
      <li v-for="(post, i) in posts" :key="i" class="post-item">
        <RouterLink :to="{ name: 'post', params: { id: i } }">
          {{ post.summary }}
        </RouterLink>
      </li>
    </ul>
  </main>

  <div>
    this is a static page, so each client has access to the X-Wing private key in order to decrypt the blog posts.
    <br></br>
    the only intention with adding the "post quantum algorithm" here is fun and to show off the potential of Rust in the browser
  </div>
</template>
