-- [[ UI Settings ]]
vim.pack.add({
	"https://github.com/j-hui/fidget.nvim",
	"https://github.com/folke/tokyonight.nvim",
	-- "https://github.com/vimpostor/vim-tpipeline",
	"https://github.com/brenoprata10/nvim-highlight-colors",
	"https://github.com/MeanderingProgrammer/render-markdown.nvim",
	"https://github.com/folke/which-key.nvim",
})

require("vim._core.ui2").enable()

vim.cmd.colorscheme("tokyonight")

require("fidget").setup({})

require("mini.cursorword").setup()
require("mini.icons").setup()
require("mini.indentscope").setup()
require("mini.statusline").setup({
	content = {
		active = function()
			local mode, mode_hl = MiniStatusline.section_mode({ trunc_width = 120 })
			local filename = MiniStatusline.section_filename({ trunc_width = 120 })
			local fileinfo = MiniStatusline.section_fileinfo({ trunc_width = 200 })
			local location = "%l|%L"
			local search = MiniStatusline.section_searchcount({ trunc_width = 75 })

			return MiniStatusline.combine_groups({
				{ hl = mode_hl, strings = { mode } },
				{ hl = "MiniStatuslineFilename", strings = { filename } },
				"%<",
				"%=",
				{ hl = "MiniStatuslineFileinfo", strings = { fileinfo } },
				{ hl = mode_hl, strings = { search, location } },
			})
		end,
	},
	use_icons = true,
})

require("nvim-highlight-colors").setup({
	render = "virtual",
	virtual_symbol = "●",
	virtual_symbol_prefix = "",
	virtual_symbol_suffix = "",
})
