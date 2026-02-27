import { createRouter, createWebHistory } from "vue-router";
import Login from "./views/Login.vue";
import Register from "./views/Register.vue";
import Lobby from "./views/Lobby.vue";
import Room from "./views/Room.vue";

const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: "/", name: "Login", component: Login },
    { path: "/register", name: "Register", component: Register },
    { path: "/lobby", name: "Lobby", component: Lobby },
    { path: "/room/:id", name: "Room", component: Room },
  ],
});

export default router;
