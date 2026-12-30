-- ---------------------------------------------------------------------------
-- Neovim minimalista con lazy.nvim (4 plugins esenciales) — Aspire Shell v2
-- Sincroniza variante clara/oscura con ~/.cache/aspire-theme/nvim-palette.lua
-- ---------------------------------------------------------------------------

vim.g.mapleader = " "
vim.g.maplocalleader = " "

local opt = vim.opt
opt.number = true
opt.relativenumber = true
opt.clipboard = "unnamedplus"
opt.mouse = "a"
opt.tabstop = 4
opt.shiftwidth = 4
opt.expandtab = true
opt.smartindent = true
opt.ignorecase = true
opt.smartcase = true
opt.termguicolors = true
opt.scrolloff = 6
opt.sidescrolloff = 6
opt.signcolumn = "yes"
opt.updatetime = 300
opt.splitright = true
opt.splitbelow = true
opt.undofile = true

-- Lectura y escritura cómoda en Markdown
vim.api.nvim_create_autocmd("FileType", {
    pattern = { "markdown", "text" },
    callback = function()
        vim.opt_local.wrap = true
        vim.opt_local.linebreak = true
        vim.opt_local.conceallevel = 2
    end,
})

-- Atajos rápidos de navegación
vim.keymap.set("n", "<leader>w", "<cmd>w<CR>", { desc = "Guardar archivo" })
vim.keymap.set("n", "<leader>q", "<cmd>q<CR>", { desc = "Cerrar ventana" })
vim.keymap.set("n", "<Esc>", "<cmd>nohlsearch<CR>", { desc = "Limpiar búsqueda" })
vim.keymap.set("n", "<C-h>", "<C-w>h")
vim.keymap.set("n", "<C-j>", "<C-w>j")
vim.keymap.set("n", "<C-k>", "<C-w>k")
vim.keymap.set("n", "<C-l>", "<C-w>l")

-- Leer paleta de Aspire si existe
local aspire_pal = { is_light = false }
local pal_path = vim.fn.expand("~/.cache/aspire-theme/nvim-palette.lua")
if vim.fn.filereadable(pal_path) == 1 then
    local ok, loaded = pcall(dofile, pal_path)
    if ok and type(loaded) == "table" then
        aspire_pal = loaded
    end
end
opt.background = aspire_pal.is_light and "light" or "dark"

-- Bootstrap de lazy.nvim (solo si hay internet al abrir Neovim por primera vez)
local lazypath = vim.fn.stdpath("data") .. "/lazy/lazy.nvim"
if not (vim.uv or vim.loop).fs_stat(lazypath) then
    local out = vim.fn.system({
        "git", "clone", "--filter=blob:none",
        "--branch=stable",
        "https://github.com/folke/lazy.nvim.git",
        lazypath,
    })
    if vim.v.shell_error ~= 0 then
        vim.notify("No se pudo clonar lazy.nvim (usando config nativa):\n" .. out, vim.log.levels.WARN)
        vim.cmd.colorscheme("habamax")
        return
    end
end
vim.opt.rtp:prepend(lazypath)

require("lazy").setup({
    -- 1. Tema japonés sincronizado (wave oscuro / lotus claro) con fondo transparente
    {
        "rebelot/kanagawa.nvim",
        priority = 1000,
        config = function()
            require("kanagawa").setup({
                transparent = true,
                theme = aspire_pal.is_light and "lotus" or "wave",
            })
            vim.cmd.colorscheme(aspire_pal.is_light and "kanagawa-lotus" or "kanagawa-wave")
        end,
    },
    -- 2. Explorador de archivos minimalista tipo Vim
    {
        "echasnovski/mini.files",
        version = false,
        config = function()
            require("mini.files").setup()
            vim.keymap.set("n", "<leader>e", function()
                require("mini.files").open()
            end, { desc = "Explorador de archivos" })
        end,
    },
    -- 3. Búsqueda fuzzy (archivos, texto y buffers)
    {
        "nvim-telescope/telescope.nvim",
        dependencies = { "nvim-lua/plenary.nvim" },
        config = function()
            local builtin = require("telescope.builtin")
            vim.keymap.set("n", "<leader>ff", builtin.find_files, { desc = "Buscar archivos" })
            vim.keymap.set("n", "<leader>fg", builtin.live_grep, { desc = "Buscar texto" })
            vim.keymap.set("n", "<leader>fb", builtin.buffers, { desc = "Buffers abiertos" })
        end,
    },
    -- 4. Cierre automático de paréntesis, comillas y llaves
    {
        "windwp/nvim-autopairs",
        event = "InsertEnter",
        opts = {},
    },
}, {
    checker = { enabled = false },
    change_detection = { notify = false },
})
