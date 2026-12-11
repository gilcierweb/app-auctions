<template>
  <div class="space-y-6">
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-bold">{{ t('auctions.admin.wallet.title') }}</h1>
        <p class="text-base-content/70">{{ t('auctions.admin.wallet.subtitle') }}</p>
      </div>
      <button class="btn btn-soft btn-primary" @click="loadWallet">
        {{ t('auctions.admin.wallet.refresh') }}
      </button>
    </div>

    <div class="grid gap-4 md:grid-cols-3">
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body">
          <p class="text-base-content/70 text-sm">{{ t('auctions.admin.wallet.availableBalance') }}</p>
          <p class="text-2xl font-bold">{{ wallet?.available_balance ?? '-' }}</p>
        </div>
      </div>
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body">
          <p class="text-base-content/70 text-sm">{{ t('auctions.admin.wallet.pendingBalance') }}</p>
          <p class="text-2xl font-bold">{{ wallet?.pending_balance ?? '-' }}</p>
        </div>
      </div>
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body">
          <p class="text-base-content/70 text-sm">{{ t('auctions.admin.wallet.currency') }}</p>
          <p class="text-2xl font-bold">{{ wallet?.currency ?? '-' }}</p>
        </div>
      </div>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="card-header border-base-200 border-b p-4">
        <h3 class="card-title">{{ t('auctions.admin.wallet.requestWithdrawal') }}</h3>
      </div>
      <div class="card-body grid gap-3 p-4 md:grid-cols-3">
        <input v-model="withdrawal.amount" class="input" :placeholder="t('auctions.admin.wallet.amount')" />
        <input v-model="withdrawal.notes" class="input md:col-span-2" :placeholder="t('auctions.admin.wallet.notes')" />
        <button class="btn btn-primary md:col-span-3" :disabled="!wallet?.id" @click="requestWithdrawal">
          {{ t('auctions.admin.wallet.request') }}
        </button>
      </div>
    </div>

    <div class="grid gap-4 lg:grid-cols-2">
      <div class="card bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b p-4">
          <h3 class="card-title">{{ t('auctions.admin.wallet.transactions') }}</h3>
        </div>
        <div class="card-body p-4">
          <ul class="menu rounded-box bg-base-200/40">
            <li v-for="item in transactions" :key="item.id">
              <span>{{ t('auctions.admin.wallet.transactionLine', { amount: item.amount, type: item.transaction_type }) }}</span>
            </li>
          </ul>
        </div>
      </div>

      <div class="card bg-base-100 shadow-sm">
        <div class="card-header border-base-200 border-b p-4">
          <h3 class="card-title">{{ t('auctions.admin.wallet.withdrawals') }}</h3>
        </div>
        <div class="card-body p-4">
          <ul class="menu rounded-box bg-base-200/40">
            <li v-for="item in withdrawals" :key="item.id">
              <span>{{ t('auctions.admin.wallet.withdrawalLine', { amount: item.amount, status: item.status }) }}</span>
            </li>
          </ul>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({ layout: 'admin' })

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

const { t } = useI18n()
const api = useApi()
const toast = useToast()

const wallet = ref<Wallet | null>(null)
const transactions = ref<WalletTx[]>([])
const withdrawals = ref<WithdrawalRow[]>([])
const withdrawal = reactive({ amount: '50.00', notes: '' })

async function loadWallet() {
  try {
    wallet.value = await api.get<Wallet>('/wallet')
    transactions.value = await api.get<WalletTx[]>('/wallet/transactions')
    withdrawals.value = await api.get<WithdrawalRow[]>('/withdrawals/me')
  } catch (error: any) {
    toast.error(error?.message || t('auctions.admin.wallet.loadError'))
  }
}

async function requestWithdrawal() {
  if (!wallet.value?.id) return

  try {
    await api.post('/withdrawals', {
      body: {
        wallet_id: wallet.value.id,
        amount: withdrawal.amount,
        notes: withdrawal.notes || null,
      },
    })
    await loadWallet()
  } catch (error: any) {
    toast.error(error?.message || t('auctions.admin.wallet.withdrawError'))
  }
}

onMounted(loadWallet)
</script>
