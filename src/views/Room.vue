<script setup lang="ts">
import { computed } from "vue";
import { useRouter, useRoute } from "vue-router";

const router = useRouter();
const route = useRoute();

const roomId = computed(() => route.params.id);

function goBack() {
  router.back();
}
</script>

<template>
  <div class="room-container">
    <header class="room-header">
      <button class="btn-back" @click="goBack">← 返回大廳</button>
      <h1>房間 {{ roomId }}</h1>
    </header>
    <div class="room-content">
      <p>房間內容即將推出...</p>
    </div>
  </div>
</template>
