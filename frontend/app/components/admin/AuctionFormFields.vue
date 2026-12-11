<template>
  <div class="space-y-6">
    <!-- Título -->
    <div class="w-full">
      <label class="label-text font-medium" for="auction-title">
        {{ t('auctions.form.title') }}
        <span class="text-error">*</span>
      </label>
      <input
        id="auction-title"
        v-model="form.title"
        type="text"
        :placeholder="t('auctions.form.titlePlaceholder')"
        class="input"
        required
      />
    </div>

    <!-- Categoria -->
    <div class="w-full">
      <label class="label-text font-medium" for="auction-category">
        {{ t('auctions.form.category') }}
        <span class="text-error">*</span>
      </label>
      <select id="auction-category" v-model="form.category_id" class="select" required>
        <option value="">{{ t('auctions.form.selectCategory') }}</option>
        <option v-for="cat in categories" :key="cat.id" :value="cat.id">
          {{ cat.name }}
        </option>
      </select>
    </div>

    <!-- Descrição -->
    <div class="w-full">
      <label class="label-text font-medium" for="auction-description">{{ t('auctions.form.description') }}</label>
      <textarea
        id="auction-description"
        v-model="form.description"
        class="textarea"
        rows="4"
        :placeholder="t('auctions.form.descriptionPlaceholder')"
      ></textarea>
    </div>

    <!-- Preços -->
    <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
      <div class="w-full">
        <label class="label-text font-medium" for="starting-price">
          {{ t('auctions.form.startingPrice') }}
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
          {{ t('auctions.form.minIncrement') }}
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
          {{ t('auctions.form.reservePrice') }}
          <span class="text-base-content/50 text-sm">{{ t('auctions.form.optional') }}</span>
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
        {{ t('auctions.form.buyNowPrice') }}
        <span class="text-base-content/50 text-sm">{{ t('auctions.form.optional') }}</span>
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

    <!-- Datas -->
    <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
      <div class="w-full">
        <label class="label-text font-medium" for="start-at">
          {{ t('auctions.form.startAt') }}
          <span class="text-error">*</span>
        </label>
        <input id="start-at" v-model="form.start_at" type="datetime-local" class="input" required />
      </div>

      <div class="w-full">
        <label class="label-text font-medium" for="end-at">
          {{ t('auctions.form.endAt') }}
          <span class="text-error">*</span>
        </label>
        <input id="end-at" v-model="form.end_at" type="datetime-local" class="input" required />
      </div>
    </div>

    <!-- Localização -->
    <div class="w-full">
      <label class="label-text font-medium" for="location">{{ t('auctions.form.location') }}</label>
      <input
        id="location"
        v-model="form.location_text"
        type="text"
        :placeholder="t('auctions.form.locationPlaceholder')"
        class="input"
      />
    </div>

    <!-- Moeda -->
    <div class="w-full md:w-1/3">
      <label class="label-text font-medium" for="currency">{{ t('auctions.form.currency') }}</label>
      <select id="currency" v-model="form.currency" class="select">
        <option value="BRL">{{ t('auctions.form.currencies.BRL') }}</option>
        <option value="USD">{{ t('auctions.form.currencies.USD') }}</option>
        <option value="EUR">{{ t('auctions.form.currencies.EUR') }}</option>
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
  start_at: string
  end_at: string
  location_text: string
  currency: string
}

interface Props {
  modelValue: FormState
  categories: Category[]
}

const props = defineProps<Props>()

const emit = defineEmits<{
  'update:modelValue': [value: FormState]
}>()

const { t } = useI18n()

// v-model over the individual fields
const form = computed({
  get: () => props.modelValue,
  set: (value) => emit('update:modelValue', value),
})
</script>
