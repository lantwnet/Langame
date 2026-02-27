const API_BASE = import.meta.env.VITE_API_BASE || "http://localhost:8080";

interface ApiOk {
  result: string;
}
interface ApiErr {
  error: string;
}

async function post<T>(path: string, body: object): Promise<T> {
  const res = await fetch(`${API_BASE}${path}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  return res.json();
}

export async function login(
  username: string,
  password: string
): Promise<string> {
  const data = await post<ApiOk & ApiErr>("/api/login", {
    username,
    password,
  });
  if (data.error) throw data.error;
  return data.result;
}

export async function register(
  username: string,
  password: string
): Promise<string> {
  const data = await post<ApiOk & ApiErr>("/api/register", {
    username,
    password,
  });
  if (data.error) throw data.error;
  return data.result;
}
