<script setup lang="ts">
import { computed } from "vue";
import { useRouter, useRoute } from "vue-router";

const router = useRouter();
const route = useRoute();

const username = computed(() => (route.query.user as string) || "User");

const rooms = [
  { id: 1, label: "初學者房" },
  { id: 2, label: "進階房" },
  { id: 3, label: "高手房" },
  { id: 4, label: "挑戰房" },
  { id: 5, label: "練習房" },
  { id: 6, label: "自由房" },
];

function enterRoom(id: number) {
  router.push(`/room/${id}`);
}

function logout() {
  router.push("/");
}
</script>

<template>
  <div class="lobby-container">
    <header class="lobby-header">
      <div class="logo">SimpleRust</div>
      <div class="user-info">
        <span class="username">{{ username }}</span>
        <button class="btn-logout" @click="logout">登出</button>
      </div>
    </header>

    <div class="lobby-content">
      <div class="room-grid">
        <div
          v-for="room in rooms"
          :key="room.id"
          class="room-card"
          @click="enterRoom(room.id)"
        >
          <div class="room-number">{{ room.id }}</div>
          <div class="room-label">{{ room.label }}</div>
        </div>
      </div>
    </div>
  </div>
</template>
