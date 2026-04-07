<template>
  <div class="space-y-6">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">Carteira</h1>
        <p class="text-base-content/70">Saldo, transações e saques</p>
      </div>
      <button class="btn btn-soft btn-primary" @click="loadWallet">Atualizar</button>
    </div>

    <div class="grid gap-4 md:grid-cols-3">
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body">
          <p class="text-base-content/70 text-sm">Saldo Disponível</p>
          <p class="text-2xl font-bold">{{ wallet?.available_balance ?? '-' }}</p>
        </div>
      </div>
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body">
          <p class="text-base-content/70 text-sm">Saldo Pendente</p>
          <p class="text-2xl font-bold">{{ wallet?.pending_balance ?? '-' }}</p>
        </div>
      </div>
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body">
          <p class="text-base-content/70 text-sm">Moeda</p>
          <p class="text-2xl font-bold">{{ wallet?.currency ?? '-' }}</p>
        </div>
      </div>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="card-header border-base-200 border-b p-4">
        <h3 class="card-title">Solicitar Saque</h3>
      </div>
      <div class="card-body grid gap-3 p-4 md:grid-cols-3">
        <input v-model="withdrawal.amount" class="input" placeholder="Valor" />
        <input v-model="withdrawal.notes" class="input md:col-span-2" placeholder="Observações" />
        <button class="btn btn-primary md:col-span-3" :disabled="!wallet?.id" @click="requestWithdrawal">Solicitar</button>
      </div>
    </div>

    <div class="grid gap-4 lg:grid-cols-2">
      <div class="card bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b p-4">
          <h3 class="card-title">Transações</h3>
        </div>
        <div class="card-body p-4">
          <ul class="menu rounded-box bg-base-200/40">
            <li v-for="item in transactions" :key="item.id">
              <span>{{ item.amount }} • tipo {{ item.transaction_type }}</span>
            </li>
          </ul>
        </div>
      </div>

      <div class="card bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b p-4">
          <h3 class="card-title">Saques</h3>
        </div>
        <div class="card-body p-4">
          <ul class="menu rounded-box bg-base-200/40">
            <li v-for="item in withdrawals" :key="item.id">
              <span>{{ item.amount }} • status {{ item.status }}</span>
            </li>
          </ul>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'default', requiresAuth: true, requiredRoles: ['admin'] })

interface Wallet {
  id: string
  available_balance: string
  pending_balance: string
  currency: string
}

interface WalletTx {
  id: string
  amount: string
  transaction_type: number
}

interface WithdrawalRow {
  id: string
  amount: string
  status: number
}

const { authFetch } = useAuth()
const wallet = ref<Wallet | null>(null)
const transactions = ref<WalletTx[]>([])
const withdrawals = ref<WithdrawalRow[]>([])
const withdrawal = reactive({ amount: '50.00', notes: '' })

async function loadWallet() {
  wallet.value = await authFetch<Wallet>('/wallet')
  transactions.value = await authFetch<WalletTx[]>('/wallet/transactions')
  withdrawals.value = await authFetch<WithdrawalRow[]>('/withdrawals/me')
}

async function requestWithdrawal() {
  if (!wallet.value?.id) return
  await authFetch('/withdrawals', {
    method: 'POST',
    body: {
      wallet_id: wallet.value.id,
      amount: withdrawal.amount,
      notes: withdrawal.notes || null,
    },
  })
  await loadWallet()
}

onMounted(loadWallet)
</script>
