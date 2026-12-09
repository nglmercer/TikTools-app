<template>
  <div class="animate-pop flex items-center gap-4 rounded-md border-l-4 border-[#f5c518] bg-[linear-gradient(135deg,#2b2413,#12121a)] px-5 py-4 text-white shadow-lg">
    <img v-if="giftIconUrl" :key="gift" :src="giftIconUrl" alt="" referrerpolicy="no-referrer" class="animate-float h-20 w-20 shrink-0 rounded-md bg-[#23233a] object-contain" />
    <div v-else class="animate-float flex h-20 w-20 shrink-0 items-center justify-center rounded-md bg-[#23233a] text-[#f5c518]">
      <svg viewBox="0 0 24 24" width="36" height="36" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="8" width="18" height="4" rx="1"/><path d="M12 8v13"/><path d="M19 12v7a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2v-7"/><path d="M7.5 8a2.5 2.5 0 0 1 0-5C11 3 12 8 12 8s1-5 4.5-5a2.5 2.5 0 0 1 0 5"/></svg>
    </div>
    <div class="min-w-0">
      <p class="truncate text-2xl font-extrabold">{{ name }}</p>
      <p class="text-lg text-[#ffffffcc]">sent {{ gift }}</p>
      <p class="text-sm text-[#ffffff80]">{{ diamonds }} diamonds</p>
    </div>
    <span :key="count" class="animate-pop ml-auto shrink-0 text-2xl font-extrabold text-[#f5c518]">x{{ count }}</span>
  </div>
</template>
