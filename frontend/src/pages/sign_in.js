import { api } from '../utils/api.js';

export function renderSignIn(container) {
    container.innerHTML = `
        <div class="min-h-screen flex items-center justify-center bg-[var(--color-bg)]">
            <div class="w-full max-w-md bg-[var(--color-bg-card)] rounded-2xl p-8 border border-[var(--color-border)]">
                <div class="text-center mb-8">
                    <svg class="mx-auto mb-4" width="48" height="48" viewBox="0 0 48 48" fill="none"><rect width="48" height="48" rx="12" fill="#6C63FF"/><path d="M14 28L24 16L34 28" stroke="white" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/><path d="M18 34L24 26L30 34" stroke="white" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/></svg>
                    <h1 class="text-2xl font-bold text-white">Sign In</h1>
                    <p class="text-sm text-zinc-500 mt-1">Welcome back to Signin</p>
                </div>
                <form id="signin-form" class="flex flex-col gap-4">
                    <div>
                        <label class="block text-sm text-zinc-400 mb-1">Email</label>
                        <input type="email" name="email" required class="w-full px-4 py-2.5 bg-[#0F0F1A] border border-[var(--color-border)] rounded-lg text-white placeholder-zinc-600 focus:outline-none focus:border-[#6C63FF]" placeholder="you@example.com">
                    </div>
                    <div>
                        <label class="block text-sm text-zinc-400 mb-1">Password</label>
                        <input type="password" name="password" required class="w-full px-4 py-2.5 bg-[#0F0F1A] border border-[var(--color-border)] rounded-lg text-white placeholder-zinc-600 focus:outline-none focus:border-[#6C63FF]" placeholder="••••••••">
                    </div>
                    <div class="flex items-center justify-between text-sm">
                        <label class="flex items-center gap-2 text-zinc-400"><input type="checkbox" name="remember" class="rounded"> Remember me</label>
                        <a href="/forgot-password" class="text-[#6C63FF] hover:underline">Forgot password?</a>
                    </div>
                    <button type="submit" class="w-full py-2.5 bg-[#6C63FF] hover:bg-[#5B54E6] text-white font-medium rounded-lg transition">Sign In</button>
                    <p class="text-center text-sm text-zinc-500">Don't have an account? <a href="/signup" class="text-[#6C63FF] hover:underline">Sign Up</a></p>
                </form>
                <div id="signin-error" class="hidden mt-4 p-3 bg-red-500/10 border border-red-500/20 rounded-lg text-red-400 text-sm text-center"></div>
            </div>
        </div>
    `;

    document.getElementById('signin-form').addEventListener('submit', async (e) => {
        e.preventDefault();
        const form = new FormData(e.target);
        const errEl = document.getElementById('signin-error');
        try {
            const res = await api.post('/auth/login', {
                email: form.get('email'),
                password: form.get('password'),
            });
            if (res.token) {
                localStorage.setItem('token', res.token);
                window.location.href = '/';
            }
        } catch (err) {
            errEl.textContent = err.message || 'Invalid credentials';
            errEl.classList.remove('hidden', 'd-none');
        }
    });
}
