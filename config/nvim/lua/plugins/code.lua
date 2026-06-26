vim.pack.add({
    "https://github.com/CRAG666/code_runner.nvim",
})

require("code_runner").setup({
    mode = "float",
    focus = true,
    startinsert = true,

    -- Terminal position and size
    float = {
        border = "rounded",
    },

    -- Map file types to run commands
    filetype = {
        -- Scripting Languages
        python = "python3 -u",
        lua = "lua",
        ruby = "ruby",
        perl = "perl",
        php = "php",
        r = "Rscript",

        -- JavaScript/TypeScript/Web
        javascript = "node",
        javascriptreact = "node",                             -- JSX files
        typescript = "ts-node",
        typescriptreact = "ts-node",                          -- TSX files
        html = "echo 'HTML files need a browser to preview'", -- Or use a simple HTTP server
        css = "echo 'CSS files need a browser to preview'",

        -- Compiled Languages (with compile + run)
        c = "cd $dir && gcc $fileName -o /tmp/$fileNameWithoutExt && /tmp/$fileNameWithoutExt",
        cpp = "cd $dir && g++ $fileName -o /tmp/$fileNameWithoutExt && /tmp/$fileNameWithoutExt",
        rust = "cd $dir && rustc $fileName && ./$fileNameWithoutExt",
        go = "go run",
        zig = "zig run",
        d = "dmd -run", -- D language

        -- Java (special case - requires class name matching filename)
        java = "cd $dir && javac $fileName && java $fileNameWithoutExt",

        -- Shell/Bash
        sh = "bash",
        bash = "bash",
        zsh = "zsh",
        fish = "fish",

        -- Functional Languages
        haskell = "runhaskell",
        erlang = "escript",
        elixir = "elixir",
        clojure = "clj",
        scala = "scala",

        -- Data Science/Math
        julia = "julia",
        matlab = "matlab -nodisplay -r \"$fileNameWithoutExt; exit\"",
        octave = "octave -qf",

        -- Markup/Text
        markdown = "glow", -- Nice terminal markdown rendering, or use: cat
        json = "jq '.',",  -- Pretty print JSON
        yaml = "cat",
        toml = "cat",
        xml = "xmllint --format -",

        -- Databases
        sql = "echo 'SQL requires a database connection'",

        -- Assembly
        asm =
        "cd $dir && nasm -f elf64 $fileName && ld -o $fileNameWithoutExt $fileNameWithoutExt.o && ./$fileNameWithoutExt",

        -- System Languages
        nim = "nim compile --run",
        crystal = "crystal",
        vlang = "v run",

        -- Old School
        fortran = "gfortran -o /tmp/$fileNameWithoutExt $fileName && /tmp/$fileNameWithoutExt",
        ada = "gnatmake $fileName && ./$fileNameWithoutExt",
        cobol = "cobc -x $fileName && ./$fileNameWithoutExt",

        -- C# (.NET Core/5+)
        cs = "dotnet run", -- Requires dotnet-script, or use: csc /out:program.exe && mono program.exe

        -- Swift
        swift = "swift",

        -- Other
        dart = "dart",
        kotlin = "kotlinc -script",
        groovy = "groovy",
    },
})
