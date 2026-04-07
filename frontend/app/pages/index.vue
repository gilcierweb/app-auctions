<template>
  <div class="min-h-screen bg-base-100">
    <!-- Section 1: Navigation -->
    <nav class="navbar rounded-box flex w-full items-center justify-between gap-2 shadow-base-300/20 shadow-sm bg-base-100 border-b border-base-200 sticky top-0 z-50 backdrop-blur bg-base-100/80">
      <div class="navbar-start max-md:w-1/4">
        <a class="link text-base-content link-neutral text-xl font-bold no-underline flex items-center gap-2" href="#">
          <span class="icon-[tabler--car] text-2xl text-primary"></span>
          <span class="gradient-text max-sm:hidden">AutoLeilão</span>
        </a>
      </div>
      <div class="navbar-center max-md:hidden">
        <ul class="menu menu-horizontal p-0 font-medium gap-1">
          <li><a href="#auctions">Leilões</a></li>
          <li><a href="#categories">Categorias</a></li>
          <li><a href="#how-it-works">Como Funciona</a></li>
          <li><a href="#faq">FAQ</a></li>
        </ul>
      </div>
      <div class="navbar-end items-center gap-2">
        <NuxtLink class="btn btn-ghost hidden sm:flex" to="auth/login">Entrar</NuxtLink>
        <div class="dropdown relative inline-flex md:hidden">
          <button id="dropdown-nav" type="button" class="dropdown-toggle btn btn-text btn-secondary btn-square" aria-haspopup="menu" aria-expanded="false" aria-label="Menu">
            <span class="icon-[tabler--menu-2] dropdown-open:hidden size-5"></span>
            <span class="icon-[tabler--x] dropdown-open:block hidden size-5"></span>
          </button>
          <ul class="dropdown-menu dropdown-open:opacity-100 hidden min-w-60" role="menu" aria-orientation="vertical" aria-labelledby="dropdown-nav">
            <li><a class="dropdown-item" href="#auctions">Leilões</a></li>
            <li><a class="dropdown-item" href="#categories">Categorias</a></li>
            <li><a class="dropdown-item" href="#how-it-works">Como Funciona</a></li>
            <li><a class="dropdown-item" href="#faq">FAQ</a></li>
            <li class="dropdown-footer gap-2">
              <button class="btn btn-primary btn-soft w-full">Entrar</button>
            </li>
          </ul>
        </div>
        <NuxtLink class="btn btn-primary max-md:btn-square" to="auth/register">
          <span class="max-md:hidden flex items-center gap-1">
            <span class="icon-[tabler--plus]"></span>
            Criar Leilão
          </span>
          <span class="icon-[tabler--plus] md:hidden"></span>
        </NuxtLink>
      </div>
    </nav>

    <!-- Section 2: Hero -->
    <section class="relative overflow-hidden bg-gradient-to-br from-base-100 via-base-200 to-base-100 py-20 lg:py-32">
      <div class="absolute inset-0 opacity-10">
        <div class="absolute top-20 left-10 w-72 h-72 bg-primary rounded-full blur-3xl"></div>
        <div class="absolute bottom-20 right-10 w-96 h-96 bg-secondary rounded-full blur-3xl"></div>
      </div>
      <div class="container mx-auto px-4 relative z-10">
        <div class="flex flex-col lg:flex-row items-center gap-12">
          <div class="lg:w-1/2 text-center lg:text-left">
            <div class="badge badge-primary badge-soft mb-4">
              <span class="icon-[carbon--fire] mr-1"></span>
              Mais de 10.000 veículos leiloados
            </div>
            <h1 class="text-4xl lg:text-6xl font-bold mb-6 leading-tight">
              Encontre seu <span class="text-primary">veículo ideal</span> pelo melhor preço
            </h1>
            <p class="text-lg text-base-content/70 mb-8 max-w-xl mx-auto lg:mx-0">
              A maior plataforma de leilões de veículos do Brasil. Carros, motos, caminhões e mais com total segurança e transparência.
            </p>
            <div class="flex flex-col sm:flex-row gap-3 justify-center lg:justify-start">
              <button class="btn btn-primary btn-lg gap-2">
                <span class="icon-[carbon--search] text-lg"></span>
                Explorar Leilões
              </button>
              <button class="btn btn-outline btn-lg gap-2">
                <span class="icon-[carbon--play-filled] text-lg"></span>
                Ver Demo
              </button>
            </div>
            <div class="mt-8 flex items-center justify-center lg:justify-start gap-4 text-sm text-base-content/60">
              <div class="flex -space-x-2">
                <div class="avatar">
                  <div class="w-8 rounded-full ring-2 ring-base-100">
                    <img src="https://api.dicebear.com/7.x/avataaars/svg?seed=Felix" alt="User" />
                  </div>
                </div>
                <div class="avatar">
                  <div class="w-8 rounded-full ring-2 ring-base-100">
                    <img src="https://api.dicebear.com/7.x/avataaars/svg?seed=Aneka" alt="User" />
                  </div>
                </div>
                <div class="avatar">
                  <div class="w-8 rounded-full ring-2 ring-base-100">
                    <img src="https://api.dicebear.com/7.x/avataaars/svg?seed=Zack" alt="User" />
                  </div>
                </div>
                <div class="avatar placeholder">
                  <div class="w-8 rounded-full ring-2 ring-base-100 bg-neutral text-neutral-content text-xs">
                    +2k
                  </div>
                </div>
              </div>
              <span>Usuários ativos agora</span>
            </div>
          </div>
          <div class="lg:w-1/2">
            <div class="relative">
              <img src="https://images.unsplash.com/photo-1492144534655-ae79c964c9d7?w=800&h=600&fit=crop" alt="Luxury Car" class="rounded-2xl shadow-2xl w-full object-cover" />
              <!-- Floating Cards -->
              <div class="absolute -bottom-4 -left-4 bg-base-100 p-4 rounded-xl shadow-lg border border-base-200">
                <div class="flex items-center gap-3">
                  <div class="w-10 h-10 rounded-full bg-success/20 flex items-center justify-center">
                    <span class="icon-[carbon--checkmark-filled] text-success"></span>
                  </div>
                  <div>
                    <p class="text-sm font-semibold">Leilão Verificado</p>
                    <p class="text-xs text-base-content/60">Garantia de autenticidade</p>
                  </div>
                </div>
              </div>
              <div class="absolute -top-4 -right-4 bg-base-100 p-4 rounded-xl shadow-lg border border-base-200">
                <div class="flex items-center gap-2">
                  <span class="icon-[carbon--timer] text-primary"></span>
                  <span class="text-sm font-semibold">Termina em 2h 45m</span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>

    <!-- Section 3: Search & Filters -->
    <section class="py-8 bg-base-100 border-b border-base-200">
      <div class="container mx-auto px-4">
        <div class="join w-full max-w-4xl mx-auto shadow-lg">
          <div class="join-item flex-1">
            <label class="input input-lg w-full join-item">
              <span class="icon-[carbon--search] text-base-content/50"></span>
              <input type="text" placeholder="Buscar por marca, modelo ou palavra-chave..." class="w-full" />
            </label>
          </div>
          <select class="select select-lg join-item hidden sm:block">
            <option>Todas as categorias</option>
            <option>Carros</option>
            <option>Motos</option>
            <option>Caminhões</option>
            <option>SUVs</option>
          </select>
          <select class="select select-lg join-item hidden md:block">
            <option>Qualquer preço</option>
            <option>Até R$ 30.000</option>
            <option>R$ 30.000 - 60.000</option>
            <option>R$ 60.000 - 100.000</option>
            <option>Acima de R$ 100.000</option>
          </select>
          <button class="btn btn-primary btn-lg join-item px-6">
            Buscar
          </button>
        </div>
      </div>
    </section>

    <!-- Section 4: Statistics -->
    <section class="py-16 bg-base-200">
      <div class="container mx-auto px-4">
        <div class="grid grid-cols-2 lg:grid-cols-4 gap-6">
          <div class="stat bg-base-100 rounded-2xl shadow-sm p-6">
            <div class="stat-figure text-primary">
              <span class="icon-[carbon--vehicle--filled] text-3xl"></span>
            </div>
            <div class="stat-title text-sm">Veículos Leiloados</div>
            <div class="stat-value text-3xl font-bold text-primary">10.2K+</div>
            <div class="stat-desc text-success">↗︎ 12% este mês</div>
          </div>
          <div class="stat bg-base-100 rounded-2xl shadow-sm p-6">
            <div class="stat-figure text-secondary">
              <span class="icon-[carbon--group] text-3xl"></span>
            </div>
            <div class="stat-title text-sm">Usuários Ativos</div>
            <div class="stat-value text-3xl font-bold text-secondary">50K+</div>
            <div class="stat-desc text-success">↗︎ 8% este mês</div>
          </div>
          <div class="stat bg-base-100 rounded-2xl shadow-sm p-6">
            <div class="stat-figure text-accent">
              <span class="icon-[carbon--money] text-3xl"></span>
            </div>
            <div class="stat-title text-sm">Valor Total em Leilões</div>
            <div class="stat-value text-3xl font-bold text-accent">R$ 500M+</div>
            <div class="stat-desc">Em transações</div>
          </div>
          <div class="stat bg-base-100 rounded-2xl shadow-sm p-6">
            <div class="stat-figure text-info">
              <span class="icon-[carbon--checkmark--filled] text-3xl"></span>
            </div>
            <div class="stat-title text-sm">Taxa de Satisfação</div>
            <div class="stat-value text-3xl font-bold text-info">98%</div>
            <div class="stat-desc">Avaliações positivas</div>
          </div>
        </div>
      </div>
    </section>

    <!-- Section 5: Categories -->
    <section id="categories" class="py-20 bg-base-100">
      <div class="container mx-auto px-4">
        <div class="text-center mb-12">
          <h2 class="text-3xl lg:text-4xl font-bold mb-4">Categorias de Veículos</h2>
          <p class="text-base-content/70 max-w-2xl mx-auto">
            Explore nossas categorias e encontre exatamente o que você procura
          </p>
        </div>
        <div class="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-6 gap-4">
          <a href="#" class="card bg-base-100 border border-base-200 hover:border-primary hover:shadow-lg transition-all group">
            <div class="card-body items-center text-center p-6">
              <div class="w-16 h-16 rounded-2xl bg-primary/10 flex items-center justify-center mb-4 group-hover:bg-primary/20 transition-colors">
                <span class="icon-[carbon--car] text-3xl text-primary"></span>
              </div>
              <h3 class="card-title text-lg">Carros</h3>
              <p class="text-sm text-base-content/60">2.450 ativos</p>
            </div>
          </a>
          <a href="#" class="card bg-base-100 border border-base-200 hover:border-secondary hover:shadow-lg transition-all group">
            <div class="card-body items-center text-center p-6">
              <div class="w-16 h-16 rounded-2xl bg-secondary/10 flex items-center justify-center mb-4 group-hover:bg-secondary/20 transition-colors">
                <span class="icon-[carbon--motorbike] text-3xl text-secondary"></span>
              </div>
              <h3 class="card-title text-lg">Motos</h3>
              <p class="text-sm text-base-content/60">1.230 ativos</p>
            </div>
          </a>
          <a href="#" class="card bg-base-100 border border-base-200 hover:border-accent hover:shadow-lg transition-all group">
            <div class="card-body items-center text-center p-6">
              <div class="w-16 h-16 rounded-2xl bg-accent/10 flex items-center justify-center mb-4 group-hover:bg-accent/20 transition-colors">
                <span class="icon-[carbon--truck] text-3xl text-accent"></span>
              </div>
              <h3 class="card-title text-lg">Caminhões</h3>
              <p class="text-sm text-base-content/60">890 ativos</p>
            </div>
          </a>
          <a href="#" class="card bg-base-100 border border-base-200 hover:border-info hover:shadow-lg transition-all group">
            <div class="card-body items-center text-center p-6">
              <div class="w-16 h-16 rounded-2xl bg-info/10 flex items-center justify-center mb-4 group-hover:bg-info/20 transition-colors">
                <span class="icon-[carbon--suv] text-3xl text-info"></span>
              </div>
              <h3 class="card-title text-lg">SUVs</h3>
              <p class="text-sm text-base-content/60">1.567 ativos</p>
            </div>
          </a>
          <a href="#" class="card bg-base-100 border border-base-200 hover:border-success hover:shadow-lg transition-all group">
            <div class="card-body items-center text-center p-6">
              <div class="w-16 h-16 rounded-2xl bg-success/10 flex items-center justify-center mb-4 group-hover:bg-success/20 transition-colors">
                <span class="icon-[carbon--electric] text-3xl text-success"></span>
              </div>
              <h3 class="card-title text-lg">Elétricos</h3>
              <p class="text-sm text-base-content/60">456 ativos</p>
            </div>
          </a>
          <a href="#" class="card bg-base-100 border border-base-200 hover:border-warning hover:shadow-lg transition-all group">
            <div class="card-body items-center text-center p-6">
              <div class="w-16 h-16 rounded-2xl bg-warning/10 flex items-center justify-center mb-4 group-hover:bg-warning/20 transition-colors">
                <span class="icon-[carbon--classic] text-3xl text-warning"></span>
              </div>
              <h3 class="card-title text-lg">Clássicos</h3>
              <p class="text-sm text-base-content/60">234 ativos</p>
            </div>
          </a>
        </div>
      </div>
    </section>

    <!-- Section 6: Featured/Live Auctions -->
    <section id="auctions" class="py-20 bg-base-200">
      <div class="container mx-auto px-4">
        <div class="flex flex-col sm:flex-row justify-between items-start sm:items-center mb-12 gap-4">
          <div>
            <h2 class="text-3xl lg:text-4xl font-bold mb-2">Leilões em Destaque</h2>
            <p class="text-base-content/70">Não perca as melhores oportunidades</p>
          </div>
          <div class="flex gap-2">
            <button class="btn btn-outline btn-sm active">Todos</button>
            <button class="btn btn-outline btn-sm">Ao Vivo</button>
            <button class="btn btn-outline btn-sm">Encerrando</button>
          </div>
        </div>
        <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
          <!-- Auction Card 1 - With Buy Now -->
          <NuxtLink to="/auctions/bmw-x5-2023" class="card bg-base-100 shadow-sm hover:shadow-xl transition-all duration-300 overflow-hidden group border border-base-200 cursor-pointer">
            <figure class="relative">
              <img src="https://images.unsplash.com/photo-1618843479313-40f8afb4b4d8?w=600&h=400&fit=crop" alt="BMW X5" class="w-full h-56 object-cover group-hover:scale-105 transition-transform duration-500" />
              <div class="absolute top-4 left-4">
                <span class="badge badge-error badge-soft gap-1.5 animate-pulse">
                  <span class="icon-[tabler--live-photo] size-4"></span>
                  AO VIVO
                </span>
              </div>
              <div class="absolute top-4 right-4">
                <button class="btn btn-circle btn-sm bg-base-100/90 hover:bg-base-100 backdrop-blur border-0 shadow-sm" @click.prevent>
                  <span class="icon-[tabler--heart] size-4 text-error"></span>
                </button>
              </div>
            </figure>
            <div class="card-body p-5">
              <div class="flex justify-between items-start mb-3">
                <div>
                  <h3 class="card-title text-lg font-semibold">BMW X5 xDrive30i</h3>
                  <p class="text-sm text-base-content/60 flex items-center gap-1 mt-1">
                    <span class="icon-[tabler--calendar] size-3.5"></span>
                    2023 • 15.000 km • São Paulo, SP
                  </p>
                </div>
              </div>
              <div class="flex items-center gap-2 mb-4">
                <div class="avatar">
                  <div class="w-7 rounded-full ring-2 ring-base-100">
                    <img src="https://api.dicebear.com/7.x/avataaars/svg?seed=John" alt="Seller" />
                  </div>
                </div>
                <span class="text-sm text-base-content/70 font-medium">João Silva</span>
                <span class="badge badge-soft badge-xs badge-success gap-1">
                  <span class="icon-[tabler--circle-check] size-3"></span>
                  Verificado
                </span>
              </div>
              <div class="divider my-2"></div>
              <div class="flex justify-between items-end">
                <div>
                  <p class="text-xs text-base-content/60 mb-1">Lance atual</p>
                  <p class="text-2xl font-bold text-primary">R$ 285.000</p>
                </div>
                <div class="text-right">
                  <p class="text-xs text-base-content/60 mb-1">Termina em</p>
                  <p class="text-sm font-mono font-semibold flex items-center gap-1">
                    <span class="icon-[tabler--clock] size-4"></span>
                    2h 34m
                  </p>
                </div>
              </div>
              <div class="mt-4 space-y-2">
                <button class="btn btn-primary w-full gap-2" @click.prevent>
                  <span class="icon-[tabler--gavel] size-4"></span>
                  Dar Lance
                </button>
                <button class="btn btn-success btn-soft w-full gap-2" @click.prevent>
                  <span class="icon-[tabler--shopping-cart] size-4"></span>
                  Comprar Agora R$ 320.000
                </button>
              </div>
            </div>
          </NuxtLink>

          <!-- Auction Card 2 - With Buy Now -->
          <NuxtLink to="/auctions/harley-fatboy-2022" class="card bg-base-100 shadow-sm hover:shadow-xl transition-all duration-300 overflow-hidden group border border-base-200 cursor-pointer">
            <figure class="relative">
              <img src="https://images.unsplash.com/photo-1568772585407-9361f9bf3a87?w=600&h=400&fit=crop" alt="Harley Davidson" class="w-full h-56 object-cover group-hover:scale-105 transition-transform duration-500" />
              <div class="absolute top-4 left-4">
                <span class="badge badge-warning badge-soft gap-1.5">
                  <span class="icon-[tabler--clock-exclamation] size-4"></span>
                  ÚLTIMAS HORAS
                </span>
              </div>
              <div class="absolute top-4 right-4">
                <button class="btn btn-circle btn-sm bg-base-100/90 hover:bg-base-100 backdrop-blur border-0 shadow-sm" @click.prevent>
                  <span class="icon-[tabler--heart-filled] size-4 text-error"></span>
                </button>
              </div>
            </figure>
            <div class="card-body p-5">
              <div class="flex justify-between items-start mb-3">
                <div>
                  <h3 class="card-title text-lg font-semibold">Harley Davidson Fat Boy</h3>
                  <p class="text-sm text-base-content/60 flex items-center gap-1 mt-1">
                    <span class="icon-[tabler--calendar] size-3.5"></span>
                    2022 • 8.500 km • Rio de Janeiro, RJ
                  </p>
                </div>
              </div>
              <div class="flex items-center gap-2 mb-4">
                <div class="avatar">
                  <div class="w-7 rounded-full ring-2 ring-base-100">
                    <img src="https://api.dicebear.com/7.x/avataaars/svg?seed=Maria" alt="Seller" />
                  </div>
                </div>
                <span class="text-sm text-base-content/70 font-medium">Maria Santos</span>
              </div>
              <div class="divider my-2"></div>
              <div class="flex justify-between items-end">
                <div>
                  <p class="text-xs text-base-content/60 mb-1">Lance atual</p>
                  <p class="text-2xl font-bold text-primary">R$ 68.500</p>
                </div>
                <div class="text-right">
                  <p class="text-xs text-base-content/60 mb-1">Termina em</p>
                  <p class="text-sm font-mono font-semibold text-error flex items-center gap-1">
                    <span class="icon-[tabler--clock] size-4"></span>
                    45m 18s
                  </p>
                </div>
              </div>
              <div class="mt-4 space-y-2">
                <button class="btn btn-primary w-full gap-2" @click.prevent>
                  <span class="icon-[tabler--gavel] size-4"></span>
                  Dar Lance
                </button>
                <button class="btn btn-success btn-soft w-full gap-2" @click.prevent>
                  <span class="icon-[tabler--shopping-cart] size-4"></span>
                  Comprar Agora R$ 75.000
                </button>
              </div>
            </div>
          </NuxtLink>

          <!-- Auction Card 3 - Coming Soon -->
          <NuxtLink to="/auctions/porsche-911-2024" class="card bg-base-100 shadow-sm hover:shadow-xl transition-all duration-300 overflow-hidden group border border-base-200 cursor-pointer">
            <figure class="relative">
              <img src="https://images.unsplash.com/photo-1558618666-fcd25c85cd64?w=600&h=400&fit=crop" alt="Porsche 911" class="w-full h-56 object-cover group-hover:scale-105 transition-transform duration-500" />
              <div class="absolute top-4 left-4">
                <span class="badge badge-primary badge-soft gap-1.5">
                  <span class="icon-[tabler--sparkles] size-4"></span>
                  NOVO
                </span>
              </div>
              <div class="absolute top-4 right-4">
                <button class="btn btn-circle btn-sm bg-base-100/90 hover:bg-base-100 backdrop-blur border-0 shadow-sm" @click.prevent>
                  <span class="icon-[tabler--heart] size-4 text-error"></span>
                </button>
              </div>
            </figure>
            <div class="card-body p-5">
              <div class="flex justify-between items-start mb-3">
                <div>
                  <h3 class="card-title text-lg font-semibold">Porsche 911 Carrera</h3>
                  <p class="text-sm text-base-content/60 flex items-center gap-1 mt-1">
                    <span class="icon-[tabler--calendar] size-3.5"></span>
                    2024 • 0 km • Belo Horizonte, MG
                  </p>
                </div>
              </div>
              <div class="flex items-center gap-2 mb-4">
                <div class="avatar">
                  <div class="w-7 rounded-full ring-2 ring-base-100">
                    <img src="https://api.dicebear.com/7.x/avataaars/svg?seed=Carlos" alt="Seller" />
                  </div>
                </div>
                <span class="text-sm text-base-content/70 font-medium">Carlos Mendes</span>
                <span class="badge badge-soft badge-xs badge-success gap-1">
                  <span class="icon-[tabler--circle-check] size-3"></span>
                  Verificado
                </span>
              </div>
              <div class="divider my-2"></div>
              <div class="flex justify-between items-end">
                <div>
                  <p class="text-xs text-base-content/60 mb-1">Lance inicial</p>
                  <p class="text-2xl font-bold text-primary">R$ 520.000</p>
                </div>
                <div class="text-right">
                  <p class="text-xs text-base-content/60 mb-1">Começa em</p>
                  <p class="text-sm font-mono font-semibold flex items-center gap-1">
                    <span class="icon-[tabler--clock] size-4"></span>
                    5h 12m
                  </p>
                </div>
              </div>
              <button class="btn btn-outline btn-primary w-full mt-4 gap-2">
                <span class="icon-[tabler--eye] size-4"></span>
                Ver Detalhes
              </button>
            </div>
          </NuxtLink>
        </div>
        <div class="text-center mt-10">
          <button class="btn btn-outline btn-lg gap-2">
            Ver Todos os Leilões
            <span class="icon-[tabler--arrow-right] size-5"></span>
          </button>
        </div>
      </div>
    </section>

    <!-- Section 7: How It Works -->
    <section id="how-it-works" class="py-20 bg-base-100">
      <div class="container mx-auto px-4">
        <div class="text-center mb-16">
          <h2 class="text-3xl lg:text-4xl font-bold mb-4">Como Funciona</h2>
          <p class="text-base-content/70 max-w-2xl mx-auto">
            Leiloar ou comprar veículos nunca foi tão fácil. Siga estes simples passos.
          </p>
        </div>
        <div class="grid grid-cols-1 md:grid-cols-2 gap-12">
          <!-- For Buyers -->
          <div class="card bg-base-200">
            <div class="card-body">
              <div class="flex items-center gap-3 mb-6">
                <div class="w-12 h-12 rounded-xl bg-primary/20 flex items-center justify-center">
                  <span class="icon-[carbon--shopping-cart] text-2xl text-primary"></span>
                </div>
                <h3 class="card-title text-2xl">Para Compradores</h3>
              </div>
              <ul class="steps steps-vertical">
                <li class="step step-primary">
                  <div class="text-left">
                    <h4 class="font-semibold">1. Cadastre-se</h4>
                    <p class="text-sm text-base-content/60">Crie sua conta gratuitamente em menos de 2 minutos</p>
                  </div>
                </li>
                <li class="step step-primary">
                  <div class="text-left">
                    <h4 class="font-semibold">2. Encontre seu veículo</h4>
                    <p class="text-sm text-base-content/60">Use filtros avançados para encontrar o veículo ideal</p>
                  </div>
                </li>
                <li class="step step-primary">
                  <div class="text-left">
                    <h4 class="font-semibold">3. Faça seus lances</h4>
                    <p class="text-sm text-base-content/60">Participe do leilão em tempo real com notificações</p>
                  </div>
                </li>
                <li class="step step-primary">
                  <div class="text-left">
                    <h4 class="font-semibold">4. Finalize a compra</h4>
                    <p class="text-sm text-base-content/60">Pague com segurança e receba seu veículo</p>
                  </div>
                </li>
              </ul>
            </div>
          </div>

          <!-- For Sellers -->
          <div class="card bg-base-200">
            <div class="card-body">
              <div class="flex items-center gap-3 mb-6">
                <div class="w-12 h-12 rounded-xl bg-secondary/20 flex items-center justify-center">
                  <span class="icon-[carbon--store] text-2xl text-secondary"></span>
                </div>
                <h3 class="card-title text-2xl">Para Vendedores</h3>
              </div>
              <ul class="steps steps-vertical">
                <li class="step step-secondary">
                  <div class="text-left">
                    <h4 class="font-semibold">1. Cadastre-se</h4>
                    <p class="text-sm text-base-content/60">Verifique sua identidade para maior confiança</p>
                  </div>
                </li>
                <li class="step step-secondary">
                  <div class="text-left">
                    <h4 class="font-semibold">2. Anuncie seu veículo</h4>
                    <p class="text-sm text-base-content/60">Adicione fotos, descrição e defina o lance inicial</p>
                  </div>
                </li>
                <li class="step step-secondary">
                  <div class="text-left">
                    <h4 class="font-semibold">3. Acompanhe os lances</h4>
                    <p class="text-sm text-base-content/60">Receba notificações de cada novo lance</p>
                  </div>
                </li>
                <li class="step step-secondary">
                  <div class="text-left">
                    <h4 class="font-semibold">4. Receba o pagamento</h4>
                    <p class="text-sm text-base-content/60">Dinheiro na conta após a entrega do veículo</p>
                  </div>
                </li>
              </ul>
            </div>
          </div>
        </div>
      </div>
    </section>

    <!-- Section 8: Testimonials -->
    <section class="py-20 bg-gradient-to-br from-primary/5 to-secondary/5">
      <div class="container mx-auto px-4">
        <div class="text-center mb-12">
          <h2 class="text-3xl lg:text-4xl font-bold mb-4">O que dizem nossos usuários</h2>
          <p class="text-base-content/70 max-w-2xl mx-auto">
            Milhares de pessoas já compraram e venderam veículos pela nossa plataforma
          </p>
        </div>
        <div class="grid grid-cols-1 md:grid-cols-3 gap-6">
          <div class="card bg-base-100 shadow-sm">
            <div class="card-body">
              <div class="flex gap-1 mb-4">
                <span class="icon-[carbon--star-filled] text-warning"></span>
                <span class="icon-[carbon--star-filled] text-warning"></span>
                <span class="icon-[carbon--star-filled] text-warning"></span>
                <span class="icon-[carbon--star-filled] text-warning"></span>
                <span class="icon-[carbon--star-filled] text-warning"></span>
              </div>
              <p class="text-base-content/80 mb-6">
                "Vendi meu carro em apenas 3 dias pelo melhor preço do mercado. O processo foi super seguro e transparente."
              </p>
              <div class="flex items-center gap-3">
                <div class="avatar">
                  <div class="w-12 rounded-full">
                    <img src="https://api.dicebear.com/7.x/avataaars/svg?seed=Roberto" alt="Roberto" />
                  </div>
                </div>
                <div>
                  <p class="font-semibold">Roberto Almeida</p>
                  <p class="text-sm text-base-content/60">Vendedor desde 2023</p>
                </div>
              </div>
            </div>
          </div>
          <div class="card bg-base-100 shadow-sm">
            <div class="card-body">
              <div class="flex gap-1 mb-4">
                <span class="icon-[carbon--star-filled] text-warning"></span>
                <span class="icon-[carbon--star-filled] text-warning"></span>
                <span class="icon-[carbon--star-filled] text-warning"></span>
                <span class="icon-[carbon--star-filled] text-warning"></span>
                <span class="icon-[carbon--star-filled] text-warning"></span>
              </div>
              <p class="text-base-content/80 mb-6">
                "Comprei uma moto Harley com 30% de desconto. A plataforma é intuitiva e as notificações em tempo real são ótimas."
              </p>
              <div class="flex items-center gap-3">
                <div class="avatar">
                  <div class="w-12 rounded-full">
                    <img src="https://api.dicebear.com/7.x/avataaars/svg?seed=Patricia" alt="Patricia" />
                  </div>
                </div>
                <div>
                  <p class="font-semibold">Patrícia Lima</p>
                  <p class="text-sm text-base-content/60">Compradora desde 2024</p>
                </div>
              </div>
            </div>
          </div>
          <div class="card bg-base-100 shadow-sm">
            <div class="card-body">
              <div class="flex gap-1 mb-4">
                <span class="icon-[carbon--star-filled] text-warning"></span>
                <span class="icon-[carbon--star-filled] text-warning"></span>
                <span class="icon-[carbon--star-filled] text-warning"></span>
                <span class="icon-[carbon--star-filled] text-warning"></span>
                <span class="icon-[carbon--star-filled] text-warning"></span>
              </div>
              <p class="text-base-content/80 mb-6">
                "Como revendedor, a plataforma me ajuda a encontrar veículos com preços competitivos. Já fiz mais de 50 leilões!"
              </p>
              <div class="flex items-center gap-3">
                <div class="avatar">
                  <div class="w-12 rounded-full">
                    <img src="https://api.dicebear.com/7.x/avataaars/svg?seed=Fernando" alt="Fernando" />
                  </div>
                </div>
                <div>
                  <p class="font-semibold">Fernando Costa</p>
                  <p class="text-sm text-base-content/60">Revendedor Profissional</p>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>

    <!-- Section 9: App Download -->
    <section class="py-20 bg-base-100">
      <div class="container mx-auto px-4">
        <div class="card bg-gradient-to-r from-primary to-secondary text-primary-content overflow-hidden">
          <div class="card-body p-8 lg:p-12">
            <div class="flex flex-col lg:flex-row items-center gap-8">
              <div class="lg:w-2/3">
                <h2 class="text-3xl lg:text-4xl font-bold mb-4">Baixe nosso aplicativo</h2>
                <p class="text-lg text-primary-content/80 mb-6">
                  Receba notificações de lances em tempo real, favorite leilões e participe de qualquer lugar. Disponível para iOS e Android.
                </p>
                <div class="flex flex-wrap gap-4">
                  <button class="btn bg-black text-white border-black hover:bg-black/80 gap-2">
                    <span class="icon-[carbon--logo--apple] text-xl"></span>
                    App Store
                  </button>
                  <button class="btn bg-black text-white border-black hover:bg-black/80 gap-2">
                    <span class="icon-[carbon--logo--google] text-xl"></span>
                    Google Play
                  </button>
                </div>
                <div class="flex gap-6 mt-6 text-sm">
                  <div class="flex items-center gap-2">
                    <span class="icon-[carbon--checkmark-filled]"></span>
                    <span>Notificações push</span>
                  </div>
                  <div class="flex items-center gap-2">
                    <span class="icon-[carbon--checkmark-filled]"></span>
                    <span>Lances rápidos</span>
                  </div>
                  <div class="flex items-center gap-2">
                    <span class="icon-[carbon--checkmark-filled]"></span>
                    <span>Chat integrado</span>
                  </div>
                </div>
              </div>
              <div class="lg:w-1/3 flex justify-center">
                <div class="relative">
                  <div class="w-64 h-[500px] bg-base-100 rounded-[3rem] border-8 border-base-300 shadow-2xl overflow-hidden">
                    <div class="p-4 bg-primary h-full">
                      <div class="bg-base-100 rounded-2xl p-4 h-full flex flex-col">
                        <div class="flex items-center gap-2 mb-4">
                          <span class="icon-[carbon--vehicle--filled] text-primary"></span>
                          <span class="font-bold text-sm">AutoLeilão</span>
                        </div>
                        <div class="space-y-2 flex-1">
                          <div class="h-20 bg-base-200 rounded-lg"></div>
                          <div class="h-20 bg-base-200 rounded-lg"></div>
                          <div class="h-20 bg-base-200 rounded-lg"></div>
                        </div>
                        <div class="flex justify-around pt-2 border-t border-base-200">
                          <span class="icon-[carbon--home] text-primary"></span>
                          <span class="icon-[carbon--search] text-base-content/40"></span>
                          <span class="icon-[carbon--favorite] text-base-content/40"></span>
                          <span class="icon-[carbon--user] text-base-content/40"></span>
                        </div>
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>

    <!-- Section 10: FAQ -->
    <section id="faq" class="py-20 bg-base-200">
      <div class="container mx-auto px-4 max-w-3xl">
        <div class="text-center mb-12">
          <h2 class="text-3xl lg:text-4xl font-bold mb-4">Perguntas Frequentes</h2>
          <p class="text-base-content/70">
            Tire suas dúvidas sobre como usar a plataforma
          </p>
        </div>
        <div class="accordion accordion-shadow *:accordion-item-active:shadow-md bg-base-100 rounded-box">
          <div class="accordion-item accordion-item-active:scale-[1.02] accordion-item-active:mb-3 active transition-transform ease-in duration-300 delay-[1ms]" id="faq-lances">
            <button class="accordion-toggle inline-flex items-center gap-x-4 px-5 py-4 text-start w-full" aria-controls="faq-lances-collapse" aria-expanded="true">
              <span class="icon-[tabler--plus] accordion-item-active:hidden text-base-content size-5 block shrink-0"></span>
              <span class="icon-[tabler--minus] accordion-item-active:block text-base-content size-5 hidden shrink-0"></span>
              <span class="text-lg font-medium">Como funcionam os lances?</span>
            </button>
            <div id="faq-lances-collapse" class="accordion-content w-full overflow-hidden transition-[height] duration-300" aria-labelledby="faq-lances" role="region">
              <div class="px-5 pb-4">
                <p class="text-base-content/70 font-normal">
                  Os lances funcionam em sistema de aumento progressivo. Cada leilão tem um incremento mínimo definido pelo vendedor. Você pode dar lances manuais ou ativar o lance automático até um valor máximo que você definir.
                </p>
              </div>
            </div>
          </div>
          <div class="accordion-item accordion-item-active:scale-[1.02] accordion-item-active:my-3 transition-transform ease-in duration-300 delay-[1ms]" id="faq-seguranca">
            <button class="accordion-toggle inline-flex items-center gap-x-4 px-5 py-4 text-start w-full" aria-controls="faq-seguranca-collapse" aria-expanded="false">
              <span class="icon-[tabler--plus] accordion-item-active:hidden text-base-content size-5 block shrink-0"></span>
              <span class="icon-[tabler--minus] accordion-item-active:block text-base-content size-5 hidden shrink-0"></span>
              <span class="text-lg font-medium">É seguro comprar pela plataforma?</span>
            </button>
            <div id="faq-seguranca-collapse" class="accordion-content hidden w-full overflow-hidden transition-[height] duration-300" aria-labelledby="faq-seguranca" role="region">
              <div class="px-5 pb-4">
                <p class="text-base-content/70 font-normal">
                  Sim! Todos os vendedores passam por verificação de identidade. O pagamento é processado com segurança e fica em escrow até a confirmação da entrega. Também temos sistema de avaliações e denúncias.
                </p>
              </div>
            </div>
          </div>
          <div class="accordion-item accordion-item-active:scale-[1.02] accordion-item-active:my-3 transition-transform ease-in duration-300 delay-[1ms]" id="faq-taxas">
            <button class="accordion-toggle inline-flex items-center gap-x-4 px-5 py-4 text-start w-full" aria-controls="faq-taxas-collapse" aria-expanded="false">
              <span class="icon-[tabler--plus] accordion-item-active:hidden text-base-content size-5 block shrink-0"></span>
              <span class="icon-[tabler--minus] accordion-item-active:block text-base-content size-5 hidden shrink-0"></span>
              <span class="text-lg font-medium">Quais as taxas da plataforma?</span>
            </button>
            <div id="faq-taxas-collapse" class="accordion-content hidden w-full overflow-hidden transition-[height] duration-300" aria-labelledby="faq-taxas" role="region">
              <div class="px-5 pb-4">
                <p class="text-base-content/70 font-normal">
                  Para compradores: gratuita. Para vendedores: cobramos uma comissão de 5% sobre o valor final do leilão apenas se o veículo for vendido. Não há taxas de anúncio ou mensalidades.
                </p>
              </div>
            </div>
          </div>
          <div class="accordion-item accordion-item-active:scale-[1.02] accordion-item-active:my-3 transition-transform ease-in duration-300 delay-[1ms]" id="faq-visita">
            <button class="accordion-toggle inline-flex items-center gap-x-4 px-5 py-4 text-start w-full" aria-controls="faq-visita-collapse" aria-expanded="false">
              <span class="icon-[tabler--plus] accordion-item-active:hidden text-base-content size-5 block shrink-0"></span>
              <span class="icon-[tabler--minus] accordion-item-active:block text-base-content size-5 hidden shrink-0"></span>
              <span class="text-lg font-medium">Posso ver o veículo antes de dar lances?</span>
            </button>
            <div id="faq-visita-collapse" class="accordion-content hidden w-full overflow-hidden transition-[height] duration-300" aria-labelledby="faq-visita" role="region">
              <div class="px-5 pb-4">
                <p class="text-base-content/70 font-normal">
                  Sim! Recomendamos que você agende uma visita presencial ou solicite um vídeo chamada com o vendedor através do nosso chat integrado. Alguns vendedores também oferecem laudo de vistoria.
                </p>
              </div>
            </div>
          </div>
          <div class="accordion-item accordion-item-active:scale-[1.02] accordion-item-active:mt-3 transition-transform ease-in duration-300 delay-[1ms]" id="faq-entrega">
            <button class="accordion-toggle inline-flex items-center gap-x-4 px-5 py-4 text-start w-full" aria-controls="faq-entrega-collapse" aria-expanded="false">
              <span class="icon-[tabler--plus] accordion-item-active:hidden text-base-content size-5 block shrink-0"></span>
              <span class="icon-[tabler--minus] accordion-item-active:block text-base-content size-5 hidden shrink-0"></span>
              <span class="text-lg font-medium">Como funciona a entrega do veículo?</span>
            </button>
            <div id="faq-entrega-collapse" class="accordion-content hidden w-full overflow-hidden transition-[height] duration-300" aria-labelledby="faq-entrega" role="region">
              <div class="px-5 pb-4">
                <p class="text-base-content/70 font-normal">
                  Após o pagamento confirmado, você e o vendedor combinam a transferência. Oferecemos parceria com transportadoras para fretes interestaduais com seguro incluso.
                </p>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>

    <!-- Section 11: Newsletter -->
    <section class="py-16 bg-primary text-primary-content">
      <div class="container mx-auto px-4">
        <div class="flex flex-col lg:flex-row items-center justify-between gap-8">
          <div class="lg:w-1/2">
            <h2 class="text-3xl font-bold mb-2">Fique por dentro das novidades</h2>
            <p class="text-primary-content/80">
              Receba alertas de novos leilões, promoções exclusivas e dicas para comprar e vender veículos.
            </p>
          </div>
          <div class="lg:w-1/2 w-full">
            <div class="join w-full">
              <input type="email" placeholder="Seu melhor e-mail" class="input input-lg join-item w-full text-base-content" />
              <button class="btn btn-secondary btn-lg join-item">
                Inscrever-se
              </button>
            </div>
            <p class="text-sm text-primary-content/60 mt-2">
              Ao se inscrever, você concorda com nossa política de privacidade.
            </p>
          </div>
        </div>
      </div>
    </section>

    <!-- Section 12: Footer -->
    <footer class="bg-neutral text-neutral-content py-16">
      <div class="container mx-auto px-4">
        <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-8 mb-12">
          <div>
            <a class="flex items-center gap-2 text-xl font-bold mb-4" href="#">
              <span class="icon-[carbon--vehicle--filled] text-2xl text-primary"></span>
              <span>AutoLeilão</span>
            </a>
            <p class="text-neutral-content/70 text-sm mb-4">
              A plataforma de leilões de veículos mais confiável do Brasil. Conectando vendedores e compradores desde 2023.
            </p>
            <div class="flex gap-3">
              <a href="#" class="btn btn-circle btn-sm bg-neutral-content/10 hover:bg-neutral-content/20">
                <span class="icon-[carbon--logo--facebook]"></span>
              </a>
              <a href="#" class="btn btn-circle btn-sm bg-neutral-content/10 hover:bg-neutral-content/20">
                <span class="icon-[carbon--logo--instagram]"></span>
              </a>
              <a href="#" class="btn btn-circle btn-sm bg-neutral-content/10 hover:bg-neutral-content/20">
                <span class="icon-[carbon--logo--linkedin]"></span>
              </a>
              <a href="#" class="btn btn-circle btn-sm bg-neutral-content/10 hover:bg-neutral-content/20">
                <span class="icon-[carbon--logo--youtube]"></span>
              </a>
            </div>
          </div>
          <div>
            <h4 class="font-bold mb-4">Para Compradores</h4>
            <ul class="space-y-2 text-sm text-neutral-content/70">
              <li><a href="#" class="hover:text-neutral-content">Como comprar</a></li>
              <li><a href="#" class="hover:text-neutral-content">Buscar leilões</a></li>
              <li><a href="#" class="hover:text-neutral-content">Lances automáticos</a></li>
              <li><a href="#" class="hover:text-neutral-content">Favoritos</a></li>
              <li><a href="#" class="hover:text-neutral-content">Financiamento</a></li>
            </ul>
          </div>
          <div>
            <h4 class="font-bold mb-4">Para Vendedores</h4>
            <ul class="space-y-2 text-sm text-neutral-content/70">
              <li><a href="#" class="hover:text-neutral-content">Como vender</a></li>
              <li><a href="#" class="hover:text-neutral-content">Criar leilão</a></li>
              <li><a href="#" class="hover:text-neutral-content">Taxas e comissões</a></li>
              <li><a href="#" class="hover:text-neutral-content">Dicas de venda</a></li>
              <li><a href="#" class="hover:text-neutral-content">Suporte ao vendedor</a></li>
            </ul>
          </div>
          <div>
            <h4 class="font-bold mb-4">Suporte</h4>
            <ul class="space-y-2 text-sm text-neutral-content/70">
              <li><a href="#" class="hover:text-neutral-content">Central de ajuda</a></li>
              <li><a href="#" class="hover:text-neutral-content">Termos de uso</a></li>
              <li><a href="#" class="hover:text-neutral-content">Privacidade</a></li>
              <li><a href="#" class="hover:text-neutral-content">Segurança</a></li>
              <li><a href="#" class="hover:text-neutral-content">Fale conosco</a></li>
            </ul>
          </div>
        </div>
        <div class="border-t border-neutral-content/10 pt-8 flex flex-col md:flex-row justify-between items-center gap-4">
          <p class="text-sm text-neutral-content/60">
            © 2024 AutoLeilão. Todos os direitos reservados.
          </p>
          <div class="flex items-center gap-4">
            <span class="text-sm text-neutral-content/60">Formas de pagamento:</span>
            <div class="flex gap-2">
              <span class="icon-[carbon--credit-card] text-neutral-content/40"></span>
              <span class="icon-[carbon--wallet] text-neutral-content/40"></span>
              <span class="icon-[carbon--money] text-neutral-content/40"></span>
            </div>
          </div>
        </div>
      </div>
    </footer>
  </div>
</template>

<script lang="ts">
definePageMeta({layout: 'landing'})
export default {
  name: 'LandingPage',
  head: {
    title: 'AutoLeilão - A maior plataforma de leilões de veículos do Brasil',
    meta: [
      { name: 'description', content: 'Compre e venda veículos em leilões ao vivo. Carros, motos, caminhões com total segurança e transparência.' }
    ]
  }
}
</script>

<style lang="scss" scoped>
.gradient-text {
  background: linear-gradient(135deg, var(--color-primary) 0%, var(--color-secondary) 100%);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  background-clip: text;
}
</style>
