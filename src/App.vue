<script setup lang="ts">
import { RouterLink, RouterView } from "vue-router";
</script>

<template>
    <nav class="topbar">
        <RouterLink to="/">&lt;home&gt;</RouterLink>
        <RouterLink to="/editor">&lt;editor&gt;</RouterLink>
    </nav>
    <RouterView />
</template>
