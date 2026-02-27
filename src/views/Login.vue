<script setup lang="ts">
import { ref } from "vue";
import { useRouter } from "vue-router";
import { login } from "../api";

const router = useRouter();
const username = ref("");
const password = ref("");
const error = ref("");
const loading = ref(false);

async function handleLogin() {
  error.value = "";
  if (!username.value || !password.value) {
    error.value = "請填寫所有欄位";
    return;
  }
  loading.value = true;
  try {
    const result = await login(username.value, password.value);
    if (result === "ok") {
      router.push({ name: "Lobby", query: { user: username.value } });
    }
  } catch (e: any) {
    error.value = e;
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <div class="auth-container">
    <div class="auth-card">
      <h1>Welcome Back</h1>
      <p class="subtitle">登入您的帳號以繼續</p>

      <div v-if="error" class="error-msg">{{ error }}</div>

      <form @submit.prevent="handleLogin">
        <div class="form-group">
          <label>使用者名稱</label>
          <input
            v-model="username"
            type="text"
            placeholder="輸入使用者名稱"
            autocomplete="username"
          />
        </div>

        <div class="form-group">
          <label>密碼</label>
          <input
            v-model="password"
            type="password"
            placeholder="輸入密碼"
            autocomplete="current-password"
          />
        </div>

        <button type="submit" class="btn-primary" :disabled="loading">
          {{ loading ? "登入中..." : "登入" }}
        </button>
      </form>

      <p class="auth-link">
        還沒有帳號？
        <router-link to="/register">立即註冊</router-link>
      </p>
    </div>
  </div>
</template>
