<template>
  <div class="space-y-6">
    <!-- Título -->
    <div class="w-full">
      <label class="label-text font-medium" for="auction-title">
        Título do Leilão
        <span class="text-error">*</span>
      </label>
      <input
        id="auction-title"
        v-model="form.title"
        type="text"
        placeholder="Ex: Honda Civic 2020 - 50.000 km"
        class="input"
        required
      />
    </div>

    <!-- Categoria -->
    <div class="w-full">
      <label class="label-text font-medium" for="auction-category">
        Categoria
        <span class="text-error">*</span>
      </label>
      <select id="auction-category" v-model="form.category_id" class="select" required>
        <option value="">Selecione uma categoria</option>
        <option v-for="cat in categories" :key="cat.id" :value="cat.id">
          {{ cat.name }}
        </option>
      </select>
    </div>

    <!-- Descrição -->
    <div class="w-full">
      <label class="label-text font-medium" for="auction-description">Descrição</label>
      <textarea
        id="auction-description"
        v-model="form.description"
        class="textarea"
        rows="4"
        placeholder="Descreva o veículo, condição, histórico, etc."
      ></textarea>
    </div>

    <!-- Preços -->
    <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
      <div class="w-full">
        <label class="label-text font-medium" for="starting-price">
          Preço Inicial
          <span class="text-error">*</span>
        </label>
        <input
          id="starting-price"
          v-model="form.starting_price"
          type="number"
          step="0.01"
          min="0"
          placeholder="0.00"
          class="input"
          required
        />
      </div>

      <div class="w-full">
        <label class="label-text font-medium" for="min-increment">
          Incremento Mínimo
          <span class="text-error">*</span>
        </label>
        <input
          id="min-increment"
          v-model="form.min_increment"
          type="number"
          step="0.01"
          min="0"
          placeholder="0.00"
          class="input"
          required
        />
      </div>

      <div class="w-full">
        <label class="label-text font-medium" for="reserve-price">
          Preço de Reserva
          <span class="text-base-content/50 text-sm">(opcional)</span>
        </label>
        <input
          id="reserve-price"
          v-model="form.reserve_price"
          type="number"
          step="0.01"
          min="0"
          placeholder="0.00"
          class="input"
        />
      </div>
    </div>

    <!-- Preço Compre Já -->
    <div class="w-full md:w-1/2">
      <label class="label-text font-medium" for="buy-now-price">
        Preço Compre Já
        <span class="text-base-content/50 text-sm">(opcional)</span>
      </label>
      <input
        id="buy-now-price"
        v-model="form.buy_now_price"
        type="number"
        step="0.01"
        min="0"
        placeholder="0.00"
        class="input"
      />
    </div>

    <!-- Status (somente para edição) -->
    <div v-if="showStatus" class="w-full md:w-1/3">
      <label class="label-text font-medium" for="auction-status">
        Status
        <span class="text-error">*</span>
      </label>
      <select id="auction-status" v-model="form.status" class="select" required>
        <option :value="1">Ativo</option>
        <option :value="2">Pausado</option>
        <option :value="3">Fechado</option>
      </select>
    </div>

    <!-- Datas -->
    <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
      <div class="w-full">
        <label class="label-text font-medium" for="start-at">
          Data de Início
          <span class="text-error">*</span>
        </label>
        <input
          id="start-at"
          v-model="form.start_at"
          type="datetime-local"
          class="input"
          required
        />
      </div>

      <div class="w-full">
        <label class="label-text font-medium" for="end-at">
          Data de Término
          <span class="text-error">*</span>
        </label>
        <input
          id="end-at"
          v-model="form.end_at"
          type="datetime-local"
          class="input"
          required
        />
      </div>
    </div>

    <!-- Localização -->
    <div class="w-full">
      <label class="label-text font-medium" for="location">Localização</label>
      <input
        id="location"
        v-model="form.location_text"
        type="text"
        placeholder="Ex: São Paulo, SP"
        class="input"
      />
    </div>

    <!-- Moeda -->
    <div class="w-full md:w-1/3">
      <label class="label-text font-medium" for="currency">Moeda</label>
      <select id="currency" v-model="form.currency" class="select">
        <option value="BRL">BRL - Real Brasileiro</option>
        <option value="USD">USD - Dólar Americano</option>
        <option value="EUR">EUR - Euro</option>
      </select>
    </div>
  </div>
</template>

<script setup lang="ts">
interface Category {
  id: string
  name: string
}

interface FormState {
  title: string
  category_id: string
  description: string
  starting_price: string
  min_increment: string
  reserve_price: string
  buy_now_price: string
  status?: number
  start_at: string
  end_at: string
  location_text: string
  currency: string
}

interface Props {
  modelValue: FormState
  categories: Category[]
  showStatus?: boolean
}

const props = withDefaults(defineProps<Props>(), {
  showStatus: false
})

const emit = defineEmits<{
  'update:modelValue': [value: FormState]
}>()

// Computed para v-model nos campos individuais
const form = computed({
  get: () => props.modelValue,
  set: (value) => emit('update:modelValue', value)
})
</script>
