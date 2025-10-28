# rust main no std

A rust app that uses no standard library that runs
on Linux. I was wondering how small a rust app could
be and run on Linux. I figured it could be done using
no_std and with guideance from the bot we succeeded:
  https://chatgpt.com/share/69004c48-9808-800c-8856-4c9d5298981f 

The code uses direct syscalls to Linux to do
basic things like write to stdout and exit and
the standard library is not used at all.
This results in a very small binary of 1040 bytes:
```
$ ls -l target/x86_64-unknown-linux-gnu/release/rust-main-no-std
-rwxr-xr-x 2 wink users 1040 Oct 27 21:44 target/x86_64-unknown-linux-gnu/release/rust-main-no-std
```

The last question I asked the bot was how make it more like a rust main
so it doesn't have "rust_main" doesn't have to be `extern "C"`. It
suuggested addding a procedural macro attribute to the function and that
injects the `extern "C"`. The reason is that rust may change the ABI so
by using the macro and _start it's possible to insulate the user code
from changes in rust. Seems like a good idea, maybe someday!

## Run

Type Ctrl-D to exit the app

```
wink@3900x 25-10-28T16:12:42.838Z:~/data/prgs/rust/rust-main-no-std (main)
$ cargo run --release
    Finished `release` profile [optimized] target(s) in 0.02s
     Running `target/x86_64-unknown-linux-gnu/release/rust-main-no-std`
argc=1
hello
hello
wink@3900x 25-10-28T16:12:55.779Z:~/data/prgs/rust/rust-main-no-std (main)
```


## Build

```
wink@3900x 25-10-28T16:08:08.516Z:~/data/prgs/rust/rust-main-no-std (main)
$ cargo clean ; cargo build --release
     Removed 33 files, 2.1MiB total
   Compiling syscalls v0.7.0
   Compiling rust-main-no-std v0.1.0 (/home/wink/data/prgs/rust/rust-main-no-std)
    Finished `release` profile [optimized] target(s) in 0.47s
wink@3900x 25-10-28T16:08:54.433Z:~/data/prgs/rust/rust-main-no-std (main)
$ ls -l target/x86_64-unknown-linux-gnu/release/rust-main-no-std
-rwxr-xr-x 2 wink users 1040 Oct 28 09:08 target/x86_64-unknown-linux-gnu/release/rust-main-no-std
wink@3900x 25-10-28T16:08:57.861Z:~/data/prgs/rust/rust-main-no-std (main)
```

Build and emit assembler, useful for seeing the code and debugging
```
wink@3900x 25-10-28T16:09:45.896Z:~/data/prgs/rust/rust-main-no-std (main)
$ cat -n target/x86_64-unknown-linux-gnu/release/deps/rust_main_no_std-6f16446b75107ee7.s
     1          .file   "rust_main_no_std.7db840e586bced-cgu.0"
     2
     3
     4          .section        .text._start,"ax",@progbits
     5          .p2align        2
     6          .globl  _start
     7          .type   _start,@function
     8  _start:
     9          movq    %rsp, %rbx
    10          movq    (%rbx), %rdi
    11          leaq    8(%rbx), %rsi
    12          leaq    8(%rsi,%rdi,8), %rdx
    13          callq   _ZN16rust_main_no_std9rust_main17hbb4b82dd8f13fe69E
    14          ud2
    15  .Ltmp0:
    16          .size   _start, .Ltmp0-_start
    17          .text
    18
    19
    20
    21
    22
    23          .section        .text.rust_eh_personality,"ax",@progbits
    24          .globl  rust_eh_personality
    25          .p2align        4
    26          .type   rust_eh_personality,@function
    27  rust_eh_personality:
    28  .Lfunc_begin0:
    29          .cfi_sections .debug_frame
    30          .cfi_startproc
    31          retq
    32  .Lfunc_end0:
    33          .size   rust_eh_personality, .Lfunc_end0-rust_eh_personality
    34          .cfi_endproc
    35
    36          .section        .text.memset,"ax",@progbits
    37          .globl  memset
    38          .p2align        4
    39          .type   memset,@function
    40  memset:
    41  .Lfunc_begin1:
    42          .cfi_startproc
    43          movq    %rdi, %rax
    44          testq   %rdx, %rdx
    45          je      .LBB1_16
    46          cmpq    $3, %rdx
    47          ja      .LBB1_3
    48          xorl    %ecx, %ecx
    49          movq    %rax, %rdi
    50          jmp     .LBB1_14
    51  .LBB1_3:
    52          movzbl  %sil, %edi
    53          cmpq    $32, %rdx
    54          jae     .LBB1_5
    55          xorl    %ecx, %ecx
    56          jmp     .LBB1_9
    57  .LBB1_5:
    58          movq    %rdx, %rcx
    59          andq    $-32, %rcx
    60          movd    %edi, %xmm0
    61          punpcklbw       %xmm0, %xmm0
    62          pshuflw $0, %xmm0, %xmm0
    63          pshufd  $0, %xmm0, %xmm0
    64          xorl    %r8d, %r8d
    65          .p2align        4
    66  .LBB1_6:
    67          movdqu  %xmm0, (%rax,%r8)
    68          movdqu  %xmm0, 16(%rax,%r8)
    69          addq    $32, %r8
    70          cmpq    %r8, %rcx
    71          jne     .LBB1_6
    72          cmpq    %rcx, %rdx
    73          je      .LBB1_16
    74          testb   $28, %dl
    75          je      .LBB1_13
    76  .LBB1_9:
    77          movq    %rcx, %r8
    78          movq    %rdx, %rcx
    79          andq    $-4, %rcx
    80          movd    %edi, %xmm0
    81          punpcklbw       %xmm0, %xmm0
    82          pshuflw $0, %xmm0, %xmm0
    83          .p2align        4
    84  .LBB1_10:
    85          movd    %xmm0, (%rax,%r8)
    86          addq    $4, %r8
    87          cmpq    %r8, %rcx
    88          jne     .LBB1_10
    89          cmpq    %rcx, %rdx
    90          je      .LBB1_16
    91  .LBB1_13:
    92          leaq    (%rax,%rcx), %rdi
    93  .LBB1_14:
    94          subq    %rcx, %rdx
    95          xorl    %ecx, %ecx
    96          .p2align        4
    97  .LBB1_15:
    98          movb    %sil, (%rdi,%rcx)
    99          incq    %rcx
   100          cmpq    %rcx, %rdx
   101          jne     .LBB1_15
   102  .LBB1_16:
   103          retq
   104  .Lfunc_end1:
   105          .size   memset, .Lfunc_end1-memset
   106          .cfi_endproc
   107
   108          .section        .text._ZN16rust_main_no_std9rust_main17hbb4b82dd8f13fe69E,"ax",@progbits
   109          .p2align        4
   110          .type   _ZN16rust_main_no_std9rust_main17hbb4b82dd8f13fe69E,@function
   111  _ZN16rust_main_no_std9rust_main17hbb4b82dd8f13fe69E:
   112  .Lfunc_begin2:
   113          .cfi_startproc
   114          movq    %rdi, %r8
   115          xorps   %xmm0, %xmm0
   116          movups  %xmm0, -16(%rsp)
   117          movups  %xmm0, -30(%rsp)
   118          movups  %xmm0, -46(%rsp)
   119          movups  %xmm0, -62(%rsp)
   120          movups  %xmm0, -78(%rsp)
   121          movups  %xmm0, -94(%rsp)
   122          movups  %xmm0, -110(%rsp)
   123          movups  %xmm0, -126(%rsp)
   124          leaq    .Lanon.3d398f7f555bc2c4f747d31fd32fd274.0(%rip), %rsi
   125          movl    $1, %eax
   126          movl    $1, %edi
   127          movl    $5, %edx
   128          #APP
   129
   130          syscall
   131
   132          #NO_APP
   133          addb    $48, %r8b
   134          movb    %r8b, -128(%rsp)
   135          movb    $10, -127(%rsp)
   136          leaq    -128(%rsp), %rsi
   137          movl    $1, %eax
   138          movl    $2, %edx
   139          #APP
   140
   141          syscall
   142
   143          #NO_APP
   144          movl    $128, %edx
   145          xorl    %eax, %eax
   146          xorl    %edi, %edi
   147          #APP
   148
   149          syscall
   150
   151          #NO_APP
   152          movq    %rax, %rdx
   153          addq    $4095, %rax
   154          cmpq    $4096, %rax
   155          jb      .LBB2_2
   156          .p2align        4
   157  .LBB2_4:
   158          movl    $1, %eax
   159          movl    $1, %edi
   160          #APP
   161
   162          syscall
   163
   164          #NO_APP
   165          movl    $128, %edx
   166          xorl    %eax, %eax
   167          xorl    %edi, %edi
   168          #APP
   169
   170          syscall
   171
   172          #NO_APP
   173          movq    %rax, %rdx
   174          addq    $4095, %rax
   175          cmpq    $4096, %rax
   176          jae     .LBB2_4
   177  .LBB2_2:
   178          movl    $60, %eax
   179          xorl    %edi, %edi
   180          #APP
   181
   182          syscall
   183
   184          #NO_APP
   185          .p2align        4
   186  .LBB2_3:
   187          jmp     .LBB2_3
   188  .Lfunc_end2:
   189          .size   _ZN16rust_main_no_std9rust_main17hbb4b82dd8f13fe69E, .Lfunc_end2-_ZN16rust_main_no_std9rust_main17hbb4b82dd8f13fe69E
   190          .cfi_endproc
   191
   192          .type   .Lanon.3d398f7f555bc2c4f747d31fd32fd274.0,@object
   193          .section        .rodata..Lanon.3d398f7f555bc2c4f747d31fd32fd274.0,"a",@progbits
   194  .Lanon.3d398f7f555bc2c4f747d31fd32fd274.0:
   195          .ascii  "argc="
   196          .size   .Lanon.3d398f7f555bc2c4f747d31fd32fd274.0, 5
   197
   198          .ident  "rustc version 1.90.0 (1159e78c4 2025-09-14)"
   199          .ident  "rustc version 1.90.0 (1159e78c4 2025-09-14)"
   200          .ident  "rustc version 1.90.0 (1159e78c4 2025-09-14)"
   201          .section        ".note.GNU-stack","",@progbits
wink@3900x 25-10-28T16:10:28.324Z:~/data/prgs/rust/rust-main-no-std (main)
```

## Debug with gdb


```
wink@3900x 25-10-28T16:15:00.455Z:~/data/prgs/rust/rust-main-no-std (main)
$ gdb target/x86_64-unknown-linux-gnu/release/rust-main-no-std 
GNU gdb (GDB) 16.3
Copyright (C) 2024 Free Software Foundation, Inc.
License GPLv3+: GNU GPL version 3 or later <http://gnu.org/licenses/gpl.html>
This is free software: you are free to change and redistribute it.
There is NO WARRANTY, to the extent permitted by law.
Type "show copying" and "show warranty" for details.
This GDB was configured as "x86_64-pc-linux-gnu".
Type "show configuration" for configuration details.
For bug reporting instructions, please see:
<https://www.gnu.org/software/gdb/bugs/>.
Find the GDB manual and other documentation resources online at:
    <http://www.gnu.org/software/gdb/documentation/>.

For help, type "help".
Type "apropos word" to search for commands related to "word"...
Reading symbols from target/x86_64-unknown-linux-gnu/release/rust-main-no-std...
(No debugging symbols found in target/x86_64-unknown-linux-gnu/release/rust-main-no-std)
(gdb) set disassemble-next-line on
(gdb) starti
Starting program: /home/wink/data/prgs/rust/rust-main-no-std/target/x86_64-unknown-linux-gnu/release/rust-main-no-std 

This GDB supports auto-downloading debuginfo from the following URLs:
  <https://debuginfod.archlinux.org>
Enable debuginfod for this session? (y or [n]) y
Debuginfod has been enabled.
To make this setting permanent, add 'set debuginfod enabled on' to .gdbinit.

Program stopped.
0x0000000000201130 in ?? ()
=> 0x0000000000201130:	48 89 e3           	mov    %rsp,%rbx
(gdb) info reg rsp
rsp            0x7fffffffdcb0      0x7fffffffdcb0
(gdb) si
0x0000000000201133 in ?? ()
=> 0x0000000000201133:	48 8b 3b           	mov    (%rbx),%rdi
(gdb) si
0x0000000000201136 in ?? ()
=> 0x0000000000201136:	48 8d 73 08        	lea    0x8(%rbx),%rsi
(gdb) si
0x000000000020113a in ?? ()
=> 0x000000000020113a:	48 8d 54 fe 08     	lea    0x8(%rsi,%rdi,8),%rdx
(gdb) si
0x000000000020113f in ?? ()
=> 0x000000000020113f:	e8 0c 00 00 00     	call   0x201150
(gdb) si
0x0000000000201150 in ?? ()
=> 0x0000000000201150:	49 89 f8           	mov    %rdi,%r8
(gdb) si
0x0000000000201153 in ?? ()
=> 0x0000000000201153:	0f 57 c0           	xorps  %xmm0,%xmm0
(gdb) si
0x0000000000201156 in ?? ()
=> 0x0000000000201156:	0f 11 44 24 f0     	movups %xmm0,-0x10(%rsp)
(gdb) si
0x000000000020115b in ?? ()
=> 0x000000000020115b:	0f 11 44 24 e2     	movups %xmm0,-0x1e(%rsp)
(gdb) continue
Continuing.
argc=1
hi
hi
[Inferior 1 (process 36086) exited normally]
(gdb) q
wink@3900x 25-10-28T16:17:12.618Z:~/data/prgs/rust/rust-main-no-std (main)
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.
