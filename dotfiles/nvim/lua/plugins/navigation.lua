vim.pack.add({
	"https://github.com/stevearc/oil.nvim",
	"https://github.com/dmtrKovalenko/fff",
	"https://github.com/christoomey/vim-tmux-navigator",
	{
		src = "https://github.com/ThePrimeagen/harpoon",
		version = "harpoon2",
	},
	"https://github.com/nvim-lua/plenary.nvim",
})

require("oil").setup()

vim.g.fff = { lazy_sync = true, debug = { enabled = true, show_scores = true } }

require("harpoon"):setup({
	settings = {
		save_on_toggle = true,
		sync_on_ui_close = true,
		key = function()
			return vim.loop.cwd()
		end,
	},
})

-- Harpoon
vim.keymap.set("n", "<leader>a", function()
	require("harpoon"):list():add()
end)
vim.keymap.set("n", "<C-e>", function()
	require("harpoon").ui:toggle_quick_menu(require("harpoon"):list())
end)

vim.keymap.set("n", "<C-h>", function()
	require("harpoon"):list():select(1)
end)
vim.keymap.set("n", "<C-t>", function()
	require("harpoon"):list():select(2)
end)
vim.keymap.set("n", "<C-n>", function()
	require("harpoon"):list():select(3)
end)
vim.keymap.set("n", "<C-s>", function()
	require("harpoon"):list():select(4)
end)

-- Toggle previous & next buffers stored within Harpoon list
vim.keymap.set("n", "<C-S-P>", function()
	require("harpoon"):list():prev()
end)
vim.keymap.set("n", "<C-S-N>", function()
	require("harpoon"):list():next()
end)
