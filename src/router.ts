import { createRouter, createWebHashHistory } from "vue-router";
import Home from "./views/Home.vue";
import Post from "./views/Post.vue";
import Editor from "./views/Editor.vue";

// Hash routing: everything stays a static file, no server rewrites needed.
// #/editor is the editor.
export const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: "/", name: "home", component: Home },
    { path: "/post/:id", name: "post", component: Post, props: true },
    { path: "/editor", name: "editor", component: Editor },
    { path: "/:pathMatch(.*)*", redirect: "/" },
  ],
});
