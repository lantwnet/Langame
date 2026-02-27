<script setup lang="ts">
import { ref } from "vue";
import { useRouter } from "vue-router";
import { register } from "../api";

const router = useRouter();
const username = ref("");
const password = ref("");
const confirmPassword = ref("");
const error = ref("");
const success = ref("");
const loading = ref(false);

async function handleRegister() {
  error.value = "";
  success.value = "";

  if (!username.value || !password.value || !confirmPassword.value) {
    error.value = "請填寫所有欄位";
    return;
  }
  if (password.value.length < 4) {
    error.value = "密碼至少需要 4 個字元";
    return;
  }
  if (password.value !== confirmPassword.value) {
    error.value = "兩次密碼輸入不一致";
    return;
  }

  loading.value = true;
  try {
    const result = await register(username.value, password.value);
    if (result === "ok") {
      success.value = "註冊成功！即將跳轉至登入頁面...";
      setTimeout(() => router.push("/"), 1500);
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
      <h1>Create Account</h1>
      <p class="subtitle">建立新帳號開始使用</p>

      <div v-if="error" class="error-msg">{{ error }}</div>
      <div v-if="success" class="success-msg">{{ success }}</div>

      <form @submit.prevent="handleRegister">
        <div class="form-group">
          <label>使用者名稱</label>
          <input
            v-model="username"
            type="text"
            placeholder="選擇一個使用者名稱"
            autocomplete="username"
          />
        </div>

        <div class="form-group">
          <label>密碼</label>
          <input
            v-model="password"
            type="password"
            placeholder="設定密碼（至少4字元）"
            autocomplete="new-password"
          />
        </div>

        <div class="form-group">
          <label>確認密碼</label>
          <input
            v-model="confirmPassword"
            type="password"
            placeholder="再次輸入密碼"
            autocomplete="new-password"
          />
        </div>

        <button type="submit" class="btn-primary" :disabled="loading">
          {{ loading ? "註冊中..." : "註冊" }}
        </button>
      </form>

      <p class="auth-link">
        已經有帳號？
        <router-link to="/">返回登入</router-link>
      </p>
    </div>
  </div>
</template>
