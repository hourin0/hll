" Vim syntax file
" Language: HLL
" Maintainer: Hourin Lauder
" Latest Revision: 6 Oct 2025

if exists("b:current_syntax")
    finish
endif

syn keyword hKeyword decl if loop asn drop
syn match hTag /#\w\+/
syn match hInclude /\v\%[^[:space:]%]+/ " what the heck "
syn match hNumber /\v(\d+(\.\d+)?)/
syn keyword hNil nil Nil
syn match hString /"[^"]*"/
syn keyword hBoolean true false
syn match hIdentifier /\v[a-zA-Z_][0-9a-zA-Z_\-\+]*/
syn match hNamespace /\v[a-zA-Z_][0-9a-zA-Z_\-\+]*\ze::/
syn match hComment /\/\/.*/
syn region hParen matchgroup=hParen start="(" end=")" contains=TOP,hParen
syn region hBrace matchgroup=hBrace start="{" end="}" contains=TOP,hBrace

syn keyword hBuiltins type
syn keyword hBuiltins print println
syn keyword hBuiltins add sub mul div mod
syn keyword hBuiltins and or not
syn keyword hBuiltins eq gr lt

hi def link hBuiltins Function
hi def link hKeyword Keyword
hi def link hTag PreProc
hi def link hInclude Include
hi def link hNumber Number
hi def link hString String
hi def link hBoolean Boolean
hi def link hNil Constant
hi def link hNamespace Constant
hi def link hIdentifier Identifier
hi def link hParen Delimiter
hi def link hComment Comment
hi def link hParen Delimiter
hi def link hBrace Delimiter

