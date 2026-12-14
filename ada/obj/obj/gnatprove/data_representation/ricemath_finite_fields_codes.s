	.file	"ricemath_finite_fields_codes.adb"
	.text
	.align 2
	.globl	ricemath_finite_fields_codes__status_kindH
	.type	ricemath_finite_fields_codes__status_kindH, @function
ricemath_finite_fields_codes__status_kindH:
.LFB2:
	.cfi_startproc
	movl	(%rsi), %edx
	movl	4(%rsi), %eax
	cmpl	%eax, %edx
	jg	.L3
	movslq	%edx, %rsi
	leal	-1(%rdx), %ecx
	subl	%edx, %eax
	leal	1(%rax), %edx
	cmpl	$1, %edx
	jle	.L4
	movslq	%ecx, %rcx
	movq	%rcx, %rax
	subq	%rsi, %rax
	movzbl	2(%rax,%rdi), %eax
	leal	(%rax,%rax,2), %eax
	andl	$15, %eax
	cmpl	$3, %edx
	jle	.L5
	subq	%rsi, %rcx
	movzbl	4(%rcx,%rdi), %ecx
	leal	(%rcx,%rcx,4), %edx
	addl	%edx, %edx
	andl	$15, %edx
	leal	(%rcx,%rcx,2), %ecx
	addl	%ecx, %eax
	andl	$15, %eax
.L2:
	leaq	status_kindG.1(%rip), %rcx
	movslq	%edx, %rdx
	cltq
	movzbl	(%rcx,%rdx), %edx
	movzbl	(%rcx,%rax), %eax
	addl	%eax, %edx
	movslq	%edx, %rax
	imulq	$-1840700269, %rax, %rax
	shrq	$32, %rax
	addl	%edx, %eax
	sarl	$2, %eax
	leal	0(,%rax,8), %ecx
	subl	%eax, %ecx
	movl	%edx, %eax
	subl	%ecx, %eax
	ret
.L3:
	movl	$0, %eax
	movl	$0, %edx
	jmp	.L2
.L4:
	movl	$0, %eax
	movl	$0, %edx
	jmp	.L2
.L5:
	movl	$0, %edx
	jmp	.L2
	.cfi_endproc
.LFE2:
	.size	ricemath_finite_fields_codes__status_kindH, .-ricemath_finite_fields_codes__status_kindH
	.align 2
	.globl	ricemath_finite_fields_codes__textIP
	.type	ricemath_finite_fields_codes__textIP, @function
ricemath_finite_fields_codes__textIP:
.LFB3:
	.cfi_startproc
	movl	$0, (%rdi)
	movabsq	$2314885530818453536, %rax
	movq	%rax, 4(%rdi)
	movq	%rax, 12(%rdi)
	movq	%rax, 20(%rdi)
	movq	%rax, 28(%rdi)
	movq	%rax, 36(%rdi)
	movq	%rax, 44(%rdi)
	movq	%rax, 52(%rdi)
	movq	%rax, 60(%rdi)
	movq	%rax, 68(%rdi)
	movq	%rax, 76(%rdi)
	ret
	.cfi_endproc
.LFE3:
	.size	ricemath_finite_fields_codes__textIP, .-ricemath_finite_fields_codes__textIP
	.align 2
	.globl	ricemath_finite_fields_codes__errorD2
	.type	ricemath_finite_fields_codes__errorD2, @function
ricemath_finite_fields_codes__errorD2:
.LFB4:
	.cfi_startproc
	cmpb	$1, %dil
	setne	%al
	ret
	.cfi_endproc
.LFE4:
	.size	ricemath_finite_fields_codes__errorD2, .-ricemath_finite_fields_codes__errorD2
	.align 2
	.globl	ricemath_finite_fields_codes__errorD3
	.type	ricemath_finite_fields_codes__errorD3, @function
ricemath_finite_fields_codes__errorD3:
.LFB5:
	.cfi_startproc
	cmpb	$2, %dil
	setne	%al
	ret
	.cfi_endproc
.LFE5:
	.size	ricemath_finite_fields_codes__errorD3, .-ricemath_finite_fields_codes__errorD3
	.align 2
	.globl	ricemath_finite_fields_codes__errorD4
	.type	ricemath_finite_fields_codes__errorD4, @function
ricemath_finite_fields_codes__errorD4:
.LFB6:
	.cfi_startproc
	subl	$4, %edi
	cmpb	$1, %dil
	seta	%al
	ret
	.cfi_endproc
.LFE6:
	.size	ricemath_finite_fields_codes__errorD4, .-ricemath_finite_fields_codes__errorD4
	.align 2
	.globl	ricemath_finite_fields_codes__errorEQ
	.type	ricemath_finite_fields_codes__errorEQ, @function
ricemath_finite_fields_codes__errorEQ:
.LFB7:
	.cfi_startproc
	movzbl	(%rdi), %eax
	cmpb	%al, (%rsi)
	je	.L11
	movl	$0, %eax
	ret
.L17:
	.cfi_def_cfa_offset 32
	.cfi_offset 3, -24
	.cfi_offset 6, -16
	movl	$0, %eax
.L10:
	addq	$8, %rsp
	.cfi_def_cfa_offset 24
	popq	%rbx
	.cfi_def_cfa_offset 16
	popq	%rbp
	.cfi_def_cfa_offset 8
	ret
.L11:
	.cfi_restore 3
	.cfi_restore 6
	pushq	%rbp
	.cfi_def_cfa_offset 16
	.cfi_offset 6, -16
	pushq	%rbx
	.cfi_def_cfa_offset 24
	.cfi_offset 3, -24
	subq	$8, %rsp
	.cfi_def_cfa_offset 32
	movq	%rdi, %rbx
	movq	%rsi, %rbp
	cmpb	$6, %al
	ja	.L13
	movzbl	%al, %eax
	leaq	.L14(%rip), %rdx
	movslq	(%rdx,%rax,4), %rax
	addq	%rdx, %rax
	jmp	*%rax
	.section	.rodata
	.align 4
	.align 4
.L14:
	.long	.L18-.L14
	.long	.L16-.L14
	.long	.L15-.L14
	.long	.L18-.L14
	.long	.L13-.L14
	.long	.L13-.L14
	.long	.L18-.L14
	.text
.L16:
	movl	8(%rsi), %eax
	cmpl	%eax, 8(%rdi)
	jne	.L17
	leaq	12(%rsi), %rsi
	leaq	12(%rdi), %rdi
	movl	$80, %edx
	call	memcmp@PLT
	testl	%eax, %eax
	jne	.L17
	movl	92(%rbp), %eax
	cmpl	%eax, 92(%rbx)
	jne	.L17
	leaq	96(%rbp), %rsi
	leaq	96(%rbx), %rdi
	movl	$80, %edx
	call	memcmp@PLT
	testl	%eax, %eax
	sete	%al
	jmp	.L10
.L15:
	movl	8(%rsi), %eax
	cmpl	%eax, 8(%rdi)
	jne	.L17
	leaq	12(%rsi), %rsi
	leaq	12(%rdi), %rdi
	movl	$80, %edx
	call	memcmp@PLT
	testl	%eax, %eax
	jne	.L17
	movq	96(%rbp), %rax
	cmpq	%rax, 96(%rbx)
	sete	%al
	jmp	.L10
.L13:
	movl	8(%rbp), %eax
	cmpl	%eax, 8(%rbx)
	jne	.L17
	leaq	12(%rbp), %rsi
	leaq	12(%rbx), %rdi
	movl	$80, %edx
	call	memcmp@PLT
	testl	%eax, %eax
	sete	%al
	jmp	.L10
.L18:
	movl	$1, %eax
	jmp	.L10
	.cfi_endproc
.LFE7:
	.size	ricemath_finite_fields_codes__errorEQ, .-ricemath_finite_fields_codes__errorEQ
	.align 2
	.globl	ricemath_finite_fields_codes__errorIP
	.type	ricemath_finite_fields_codes__errorIP, @function
ricemath_finite_fields_codes__errorIP:
.LFB8:
	.cfi_startproc
	movb	%sil, (%rdi)
	cmpb	$6, %sil
	ja	.L23
	movzbl	%sil, %esi
	leaq	.L25(%rip), %rdx
	movslq	(%rdx,%rsi,4), %rax
	addq	%rdx, %rax
	jmp	*%rax
	.section	.rodata
	.align 4
	.align 4
.L25:
	.long	.L22-.L25
	.long	.L27-.L25
	.long	.L26-.L25
	.long	.L22-.L25
	.long	.L23-.L25
	.long	.L23-.L25
	.long	.L22-.L25
	.text
.L27:
	movl	$0, 8(%rdi)
	movabsq	$2314885530818453536, %rax
	movq	%rax, 12(%rdi)
	movq	%rax, 20(%rdi)
	movq	%rax, 28(%rdi)
	movq	%rax, 36(%rdi)
	movq	%rax, 44(%rdi)
	movq	%rax, 52(%rdi)
	movq	%rax, 60(%rdi)
	movq	%rax, 68(%rdi)
	movq	%rax, 76(%rdi)
	movq	%rax, 84(%rdi)
	movl	$0, 92(%rdi)
	movq	%rax, 96(%rdi)
	movq	%rax, 104(%rdi)
	movq	%rax, 112(%rdi)
	movq	%rax, 120(%rdi)
	movq	%rax, 128(%rdi)
	movq	%rax, 136(%rdi)
	movq	%rax, 144(%rdi)
	movq	%rax, 152(%rdi)
	movq	%rax, 160(%rdi)
	movq	%rax, 168(%rdi)
.L22:
	ret
.L26:
	movl	$0, 8(%rdi)
	movabsq	$2314885530818453536, %rax
	movq	%rax, 12(%rdi)
	movq	%rax, 20(%rdi)
	movq	%rax, 28(%rdi)
	movq	%rax, 36(%rdi)
	movq	%rax, 44(%rdi)
	movq	%rax, 52(%rdi)
	movq	%rax, 60(%rdi)
	movq	%rax, 68(%rdi)
	movq	%rax, 76(%rdi)
	movq	%rax, 84(%rdi)
	movq	$0, 96(%rdi)
	jmp	.L22
.L23:
	movl	$0, 8(%rdi)
	movabsq	$2314885530818453536, %rax
	movq	%rax, 12(%rdi)
	movq	%rax, 20(%rdi)
	movq	%rax, 28(%rdi)
	movq	%rax, 36(%rdi)
	movq	%rax, 44(%rdi)
	movq	%rax, 52(%rdi)
	movq	%rax, 60(%rdi)
	movq	%rax, 68(%rdi)
	movq	%rax, 76(%rdi)
	movq	%rax, 84(%rdi)
	jmp	.L22
	.cfi_endproc
.LFE8:
	.size	ricemath_finite_fields_codes__errorIP, .-ricemath_finite_fields_codes__errorIP
	.align 2
	.globl	ricemath_finite_fields_codes__fpIP
	.type	ricemath_finite_fields_codes__fpIP, @function
ricemath_finite_fields_codes__fpIP:
.LFB9:
	.cfi_startproc
	movl	$2, %eax
	ret
	.cfi_endproc
.LFE9:
	.size	ricemath_finite_fields_codes__fpIP, .-ricemath_finite_fields_codes__fpIP
	.align 2
	.globl	ricemath_finite_fields_codes__Tcoeff_arrayBIP
	.type	ricemath_finite_fields_codes__Tcoeff_arrayBIP, @function
ricemath_finite_fields_codes__Tcoeff_arrayBIP:
.LFB10:
	.cfi_startproc
	ret
	.cfi_endproc
.LFE10:
	.size	ricemath_finite_fields_codes__Tcoeff_arrayBIP, .-ricemath_finite_fields_codes__Tcoeff_arrayBIP
	.align 2
	.globl	ricemath_finite_fields_codes__factorIP
	.type	ricemath_finite_fields_codes__factorIP, @function
ricemath_finite_fields_codes__factorIP:
.LFB11:
	.cfi_startproc
	subq	$8, %rsp
	.cfi_def_cfa_offset 16
	movl	$0, (%rdi)
	movl	$0, 4(%rdi)
	addq	$8, %rdi
	movl	$260, %edx
	movl	$0, %esi
	call	memset@PLT
	addq	$8, %rsp
	.cfi_def_cfa_offset 8
	ret
	.cfi_endproc
.LFE11:
	.size	ricemath_finite_fields_codes__factorIP, .-ricemath_finite_fields_codes__factorIP
	.align 2
	.globl	ricemath_finite_fields_codes__binary_decodedIP
	.type	ricemath_finite_fields_codes__binary_decodedIP, @function
ricemath_finite_fields_codes__binary_decodedIP:
.LFB12:
	.cfi_startproc
	movq	$0, (%rdi)
	movq	$0, 8(%rdi)
	movl	$0, 16(%rdi)
	ret
	.cfi_endproc
.LFE12:
	.size	ricemath_finite_fields_codes__binary_decodedIP, .-ricemath_finite_fields_codes__binary_decodedIP
	.align 2
	.globl	ricemath_finite_fields_codes__Tmodulus_arrayBIP
	.type	ricemath_finite_fields_codes__Tmodulus_arrayBIP, @function
ricemath_finite_fields_codes__Tmodulus_arrayBIP:
.LFB13:
	.cfi_startproc
	ret
	.cfi_endproc
.LFE13:
	.size	ricemath_finite_fields_codes__Tmodulus_arrayBIP, .-ricemath_finite_fields_codes__Tmodulus_arrayBIP
	.align 2
	.globl	ricemath_finite_fields_codes__ext_fieldIP
	.type	ricemath_finite_fields_codes__ext_fieldIP, @function
ricemath_finite_fields_codes__ext_fieldIP:
.LFB14:
	.cfi_startproc
	movl	$2, (%rdi)
	movl	$0, 4(%rdi)
	pxor	%xmm0, %xmm0
	movups	%xmm0, 8(%rdi)
	movups	%xmm0, 24(%rdi)
	movups	%xmm0, 40(%rdi)
	movups	%xmm0, 56(%rdi)
	movups	%xmm0, 72(%rdi)
	movups	%xmm0, 88(%rdi)
	movups	%xmm0, 104(%rdi)
	movups	%xmm0, 120(%rdi)
	movl	$0, 136(%rdi)
	ret
	.cfi_endproc
.LFE14:
	.size	ricemath_finite_fields_codes__ext_fieldIP, .-ricemath_finite_fields_codes__ext_fieldIP
	.section	.rodata
	.align 8
.LC3:
	.ascii	"ricemath_finite_fields_codes.ads"
	.zero	1
	.text
	.align 2
	.globl	ricemath_finite_fields_codes__image
	.type	ricemath_finite_fields_codes__image, @function
ricemath_finite_fields_codes__image:
.LFB15:
	.cfi_startproc
	pushq	%rbp
	.cfi_def_cfa_offset 16
	.cfi_offset 6, -16
	pushq	%rbx
	.cfi_def_cfa_offset 24
	.cfi_offset 3, -24
	subq	$8, %rsp
	.cfi_def_cfa_offset 32
	movl	(%rdi), %ebx
	cmpl	$80, %ebx
	ja	.L48
	movq	%rdi, %rbp
	testl	%ebx, %ebx
	movl	$0, %eax
	cmovs	%eax, %ebx
	movslq	%ebx, %rdi
	addq	$11, %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movl	$1, (%rax)
	movl	0(%rbp), %edx
	movl	%edx, 4(%rax)
	leaq	8(%rax), %rdx
	leaq	4(%rbp), %rsi
	cmpl	$64, %ebx
	jnb	.L37
	testb	$32, %bl
	jne	.L49
	testb	$16, %bl
	jne	.L50
	testb	$8, %bl
	jne	.L51
	testb	$4, %bl
	jne	.L52
	testl	%ebx, %ebx
	je	.L38
	movzbl	4(%rbp), %ecx
	movb	%cl, 8(%rax)
	testb	$2, %bl
	jne	.L53
.L38:
	xchgq	%rdx, %rax
	addq	$8, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 24
	popq	%rbx
	.cfi_def_cfa_offset 16
	popq	%rbp
	.cfi_def_cfa_offset 8
	ret
.L48:
	.cfi_restore_state
	movl	$34, %esi
	leaq	.LC3(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L49:
	movdqu	4(%rbp), %xmm0
	movups	%xmm0, 8(%rax)
	movdqu	16(%rsi), %xmm0
	movups	%xmm0, 16(%rdx)
	movl	%ebx, %ebx
	leaq	32(%rdx,%rbx), %rcx
	leaq	32(%rsi,%rbx), %rsi
	movdqu	-64(%rsi), %xmm0
	movups	%xmm0, -64(%rcx)
	movdqu	-48(%rsi), %xmm0
	movups	%xmm0, -48(%rcx)
	jmp	.L38
.L50:
	movdqu	4(%rbp), %xmm0
	movups	%xmm0, 8(%rax)
	movl	%ebx, %ebx
	movdqu	-16(%rsi,%rbx), %xmm0
	movups	%xmm0, -16(%rdx,%rbx)
	jmp	.L38
.L51:
	movq	4(%rbp), %rcx
	movq	%rcx, 8(%rax)
	movl	%ebx, %ebx
	movq	-8(%rsi,%rbx), %rcx
	movq	%rcx, -8(%rdx,%rbx)
	jmp	.L38
.L52:
	movl	4(%rbp), %ecx
	movl	%ecx, 8(%rax)
	movl	%ebx, %ebx
	movl	-4(%rsi,%rbx), %ecx
	movl	%ecx, -4(%rdx,%rbx)
	jmp	.L38
.L53:
	movl	%ebx, %ebx
	movzwl	-2(%rsi,%rbx), %ecx
	movw	%cx, -2(%rdx,%rbx)
	jmp	.L38
.L37:
	movl	%ebx, %ecx
	leaq	(%rdx,%rcx), %rdi
	addq	%rsi, %rcx
	movdqu	-64(%rcx), %xmm0
	movups	%xmm0, -64(%rdi)
	movdqu	-48(%rcx), %xmm0
	movups	%xmm0, -48(%rdi)
	movdqu	-32(%rcx), %xmm0
	movups	%xmm0, -32(%rdi)
	movdqu	-16(%rcx), %xmm0
	movups	%xmm0, -16(%rdi)
	subl	$1, %ebx
	cmpl	$64, %ebx
	jb	.L38
	andl	$-64, %ebx
	movl	$0, %edi
.L44:
	movl	%edi, %ecx
	movdqu	(%rsi,%rcx), %xmm3
	movdqu	16(%rsi,%rcx), %xmm2
	movdqu	32(%rsi,%rcx), %xmm1
	movdqu	48(%rsi,%rcx), %xmm0
	movups	%xmm3, (%rdx,%rcx)
	movups	%xmm2, 16(%rdx,%rcx)
	movups	%xmm1, 32(%rdx,%rcx)
	movups	%xmm0, 48(%rdx,%rcx)
	addl	$64, %edi
	cmpl	%ebx, %edi
	jb	.L44
	jmp	.L38
	.cfi_endproc
.LFE15:
	.size	ricemath_finite_fields_codes__image, .-ricemath_finite_fields_codes__image
	.section	.rodata.str1.8,"aMS",@progbits,1
	.align 8
.LC4:
	.string	"failed precondition from ricemath_finite_fields_codes.ads:31"
	.section	.rodata
	.align 8
.LC5:
	.ascii	"ricemath_finite_fields_codes.adb"
	.zero	1
	.align 8
.LC0:
	.long	1
	.long	60
	.text
	.align 2
	.globl	ricemath_finite_fields_codes__to_text
	.type	ricemath_finite_fields_codes__to_text, @function
ricemath_finite_fields_codes__to_text:
.LFB16:
	.cfi_startproc
	subq	$104, %rsp
	.cfi_def_cfa_offset 112
	movq	%rdi, %rcx
	movl	4(%rdx), %eax
	movl	(%rdx), %r8d
	movslq	%r8d, %r9
	movslq	%eax, %rdi
	leaq	79(%r9), %rdx
	cmpq	%rdi, %rdx
	jl	.L72
	movabsq	$2314885530818453536, %r10
	movq	%r10, 4(%rsp)
	movq	%r10, 12(%rsp)
	movq	%r10, 20(%rsp)
	movq	%r10, 28(%rsp)
	movq	%r10, 36(%rsp)
	movq	%r10, 44(%rsp)
	movq	%r10, 52(%rsp)
	movq	%r10, 60(%rsp)
	movq	%r10, 68(%rsp)
	movq	%r10, 76(%rsp)
	cmpl	%r8d, %eax
	jl	.L68
	leal	1(%rax), %edx
	subl	%r8d, %edx
	cmpl	$80, %edx
	jg	.L73
	testl	%edx, %edx
	movl	$0, %eax
	cmovns	%edx, %eax
	movslq	%eax, %r8
	subq	%r9, %rdi
	addq	$1, %rdi
	cmpq	%rdi, %r8
	jne	.L67
	movq	%r8, %rax
	jmp	.L56
.L72:
	leaq	.LC4(%rip), %rdi
	leaq	.LC0(%rip), %rsi
	call	system__assertions__raise_assert_failure@PLT
.L73:
	movl	$10, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Range_Check@PLT
.L67:
	movl	$11, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Length_Check@PLT
.L68:
	movl	$0, %edx
	movl	$0, %eax
.L56:
	movl	%edx, (%rsp)
	leaq	4(%rsp), %rdi
	movl	%eax, %edx
	cmpl	$64, %eax
	jnb	.L58
	testb	$32, %al
	jne	.L74
	testb	$16, %al
	jne	.L75
	testb	$8, %al
	jne	.L76
	testb	$4, %al
	jne	.L77
	testl	%eax, %eax
	je	.L59
	movzbl	(%rsi), %edx
	movb	%dl, 4(%rsp)
	testb	$2, %al
	jne	.L78
.L59:
	movdqa	(%rsp), %xmm4
	movups	%xmm4, (%rcx)
	movdqa	16(%rsp), %xmm5
	movups	%xmm5, 16(%rcx)
	movdqa	32(%rsp), %xmm6
	movups	%xmm6, 32(%rcx)
	movdqa	48(%rsp), %xmm7
	movups	%xmm7, 48(%rcx)
	movdqa	64(%rsp), %xmm1
	movups	%xmm1, 64(%rcx)
	movl	80(%rsp), %eax
	movl	%eax, 80(%rcx)
	movq	%rcx, %rax
	addq	$104, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 8
	ret
.L74:
	.cfi_restore_state
	movdqu	(%rsi), %xmm0
	movups	%xmm0, 4(%rsp)
	movdqu	16(%rsi), %xmm0
	movups	%xmm0, 20(%rsp)
	movl	%eax, %edx
	leaq	32(%rdi,%rdx), %rax
	leaq	32(%rsi,%rdx), %rdx
	movdqu	-64(%rdx), %xmm0
	movups	%xmm0, -64(%rax)
	movdqu	-48(%rdx), %xmm0
	movups	%xmm0, -48(%rax)
	jmp	.L59
.L75:
	movdqu	(%rsi), %xmm0
	movups	%xmm0, 4(%rsp)
	movl	%eax, %edx
	movdqu	-16(%rsi,%rdx), %xmm0
	movups	%xmm0, -16(%rdi,%rdx)
	jmp	.L59
.L76:
	movq	(%rsi), %rax
	movq	%rax, 4(%rsp)
	movl	%edx, %edx
	movq	-8(%rsi,%rdx), %rax
	movq	%rax, -8(%rdi,%rdx)
	jmp	.L59
.L77:
	movl	(%rsi), %eax
	movl	%eax, 4(%rsp)
	movl	%edx, %edx
	movl	-4(%rsi,%rdx), %eax
	movl	%eax, -4(%rdi,%rdx)
	jmp	.L59
.L78:
	movl	%eax, %eax
	movzwl	-2(%rsi,%rax), %edx
	movw	%dx, -2(%rdi,%rax)
	jmp	.L59
.L58:
	movl	%eax, %edx
	leaq	(%rdi,%rdx), %r8
	addq	%rsi, %rdx
	movdqu	-64(%rdx), %xmm0
	movups	%xmm0, -64(%r8)
	movdqu	-48(%rdx), %xmm0
	movups	%xmm0, -48(%r8)
	movdqu	-32(%rdx), %xmm0
	movups	%xmm0, -32(%r8)
	movdqu	-16(%rdx), %xmm0
	movups	%xmm0, -16(%r8)
	leal	-1(%rax), %edx
	cmpl	$64, %edx
	jb	.L59
	andl	$-64, %edx
	movl	$0, %r8d
.L65:
	movl	%r8d, %eax
	movdqu	(%rsi,%rax), %xmm3
	movdqu	16(%rsi,%rax), %xmm2
	movdqu	32(%rsi,%rax), %xmm1
	movdqu	48(%rsi,%rax), %xmm0
	movups	%xmm3, (%rdi,%rax)
	movups	%xmm2, 16(%rdi,%rax)
	movups	%xmm1, 32(%rdi,%rax)
	movups	%xmm0, 48(%rdi,%rax)
	addl	$64, %r8d
	cmpl	%edx, %r8d
	jb	.L65
	jmp	.L59
	.cfi_endproc
.LFE16:
	.size	ricemath_finite_fields_codes__to_text, .-ricemath_finite_fields_codes__to_text
	.section	.rodata.str1.8
	.align 8
.LC6:
	.string	"failed precondition from ricemath_finite_fields_codes.ads:72"
	.text
	.align 2
	.globl	ricemath_finite_fields_codes__invalid
	.type	ricemath_finite_fields_codes__invalid, @function
ricemath_finite_fields_codes__invalid:
.LFB17:
	.cfi_startproc
	pushq	%r14
	.cfi_def_cfa_offset 16
	.cfi_offset 14, -16
	pushq	%rbp
	.cfi_def_cfa_offset 24
	.cfi_offset 6, -24
	pushq	%rbx
	.cfi_def_cfa_offset 32
	.cfi_offset 3, -32
	subq	$368, %rsp
	.cfi_def_cfa_offset 400
	movq	%rcx, %r14
	movslq	(%rdx), %rax
	addq	$79, %rax
	movslq	4(%rdx), %rcx
	cmpq	%rcx, %rax
	jl	.L83
	movq	%rdi, %rbx
	movq	%r8, %rbp
	movslq	(%r8), %rax
	addq	$79, %rax
	movslq	4(%r8), %rcx
	cmpq	%rcx, %rax
	jl	.L84
	movq	%rsp, %rdi
	call	ricemath_finite_fields_codes__to_text
	movdqa	(%rsp), %xmm0
	movups	%xmm0, 200(%rsp)
	movdqa	16(%rsp), %xmm1
	movups	%xmm1, 216(%rsp)
	movdqa	32(%rsp), %xmm2
	movups	%xmm2, 232(%rsp)
	movdqa	48(%rsp), %xmm3
	movups	%xmm3, 248(%rsp)
	movdqa	64(%rsp), %xmm4
	movups	%xmm4, 264(%rsp)
	movl	80(%rsp), %eax
	movl	%eax, 280(%rsp)
	leaq	96(%rsp), %rdi
	movq	%r14, %rsi
	movq	%rbp, %rdx
	call	ricemath_finite_fields_codes__to_text
	movdqa	96(%rsp), %xmm5
	movups	%xmm5, 284(%rsp)
	movdqa	112(%rsp), %xmm6
	movups	%xmm6, 300(%rsp)
	movdqa	128(%rsp), %xmm7
	movups	%xmm7, 316(%rsp)
	movdqa	144(%rsp), %xmm0
	movups	%xmm0, 332(%rsp)
	movdqa	160(%rsp), %xmm1
	movups	%xmm1, 348(%rsp)
	movl	176(%rsp), %eax
	movl	%eax, 364(%rsp)
	movb	$1, 192(%rsp)
	movdqa	192(%rsp), %xmm2
	movups	%xmm2, (%rbx)
	movdqa	208(%rsp), %xmm3
	movups	%xmm3, 16(%rbx)
	movdqa	224(%rsp), %xmm4
	movups	%xmm4, 32(%rbx)
	movdqa	240(%rsp), %xmm5
	movups	%xmm5, 48(%rbx)
	movdqa	256(%rsp), %xmm6
	movups	%xmm6, 64(%rbx)
	movdqa	272(%rsp), %xmm7
	movups	%xmm7, 80(%rbx)
	movdqa	288(%rsp), %xmm0
	movups	%xmm0, 96(%rbx)
	movdqa	304(%rsp), %xmm1
	movups	%xmm1, 112(%rbx)
	movdqa	320(%rsp), %xmm2
	movups	%xmm2, 128(%rbx)
	movdqa	336(%rsp), %xmm3
	movups	%xmm3, 144(%rbx)
	movdqa	352(%rsp), %xmm4
	movups	%xmm4, 160(%rbx)
	movq	%rbx, %rax
	addq	$368, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 32
	popq	%rbx
	.cfi_def_cfa_offset 24
	popq	%rbp
	.cfi_def_cfa_offset 16
	popq	%r14
	.cfi_def_cfa_offset 8
	ret
.L83:
	.cfi_restore_state
	leaq	.LC6(%rip), %rdi
	leaq	.LC0(%rip), %rsi
	call	system__assertions__raise_assert_failure@PLT
.L84:
	leaq	.LC6(%rip), %rdi
	leaq	.LC0(%rip), %rsi
	call	system__assertions__raise_assert_failure@PLT
	.cfi_endproc
.LFE17:
	.size	ricemath_finite_fields_codes__invalid, .-ricemath_finite_fields_codes__invalid
	.section	.rodata.str1.8
	.align 8
.LC7:
	.string	"failed precondition from ricemath_finite_fields_codes.ads:76"
	.text
	.align 2
	.globl	ricemath_finite_fields_codes__buffer_too_small_error
	.type	ricemath_finite_fields_codes__buffer_too_small_error, @function
ricemath_finite_fields_codes__buffer_too_small_error:
.LFB18:
	.cfi_startproc
	pushq	%r14
	.cfi_def_cfa_offset 16
	.cfi_offset 14, -16
	pushq	%rbx
	.cfi_def_cfa_offset 24
	.cfi_offset 3, -24
	subq	$216, %rsp
	.cfi_def_cfa_offset 240
	movq	%rcx, %r14
	movslq	(%rdx), %rax
	addq	$79, %rax
	movslq	4(%rdx), %rcx
	cmpq	%rcx, %rax
	jl	.L88
	movq	%rdi, %rbx
	movq	%rsp, %rdi
	call	ricemath_finite_fields_codes__to_text
	movdqa	(%rsp), %xmm0
	movups	%xmm0, 104(%rsp)
	movdqa	16(%rsp), %xmm1
	movups	%xmm1, 120(%rsp)
	movdqa	32(%rsp), %xmm2
	movups	%xmm2, 136(%rsp)
	movdqa	48(%rsp), %xmm3
	movups	%xmm3, 152(%rsp)
	movdqa	64(%rsp), %xmm4
	movups	%xmm4, 168(%rsp)
	movl	80(%rsp), %eax
	movl	%eax, 184(%rsp)
	movb	$2, 96(%rsp)
	movdqa	96(%rsp), %xmm5
	movups	%xmm5, (%rbx)
	movdqa	112(%rsp), %xmm6
	movups	%xmm6, 16(%rbx)
	movdqa	128(%rsp), %xmm7
	movups	%xmm7, 32(%rbx)
	movdqa	144(%rsp), %xmm0
	movups	%xmm0, 48(%rbx)
	movdqa	160(%rsp), %xmm1
	movups	%xmm1, 64(%rbx)
	movdqa	176(%rsp), %xmm2
	movups	%xmm2, 80(%rbx)
	movq	%r14, 96(%rbx)
	movq	%rbx, %rax
	addq	$216, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 24
	popq	%rbx
	.cfi_def_cfa_offset 16
	popq	%r14
	.cfi_def_cfa_offset 8
	ret
.L88:
	.cfi_restore_state
	leaq	.LC7(%rip), %rdi
	leaq	.LC0(%rip), %rsi
	call	system__assertions__raise_assert_failure@PLT
	.cfi_endproc
.LFE18:
	.size	ricemath_finite_fields_codes__buffer_too_small_error, .-ricemath_finite_fields_codes__buffer_too_small_error
	.section	.rodata.str1.8
	.align 8
.LC8:
	.string	"failed precondition from ricemath_finite_fields_codes.ads:79"
	.text
	.align 2
	.globl	ricemath_finite_fields_codes__no_value_error
	.type	ricemath_finite_fields_codes__no_value_error, @function
ricemath_finite_fields_codes__no_value_error:
.LFB19:
	.cfi_startproc
	pushq	%rbx
	.cfi_def_cfa_offset 16
	.cfi_offset 3, -16
	subq	$192, %rsp
	.cfi_def_cfa_offset 208
	movslq	(%rdx), %rax
	addq	$79, %rax
	movslq	4(%rdx), %rcx
	cmpq	%rcx, %rax
	jl	.L92
	movq	%rdi, %rbx
	movq	%rsp, %rdi
	call	ricemath_finite_fields_codes__to_text
	movdqa	(%rsp), %xmm0
	movups	%xmm0, 104(%rsp)
	movdqa	16(%rsp), %xmm1
	movups	%xmm1, 120(%rsp)
	movdqa	32(%rsp), %xmm2
	movups	%xmm2, 136(%rsp)
	movdqa	48(%rsp), %xmm3
	movups	%xmm3, 152(%rsp)
	movdqa	64(%rsp), %xmm4
	movups	%xmm4, 168(%rsp)
	movl	80(%rsp), %eax
	movl	%eax, 184(%rsp)
	movb	$4, 96(%rsp)
	movdqa	96(%rsp), %xmm5
	movups	%xmm5, (%rbx)
	movdqa	112(%rsp), %xmm6
	movups	%xmm6, 16(%rbx)
	movdqa	128(%rsp), %xmm7
	movups	%xmm7, 32(%rbx)
	movdqa	144(%rsp), %xmm0
	movups	%xmm0, 48(%rbx)
	movdqa	160(%rsp), %xmm1
	movups	%xmm1, 64(%rbx)
	movdqa	176(%rsp), %xmm2
	movups	%xmm2, 80(%rbx)
	movq	%rbx, %rax
	addq	$192, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 16
	popq	%rbx
	.cfi_def_cfa_offset 8
	ret
.L92:
	.cfi_restore_state
	leaq	.LC8(%rip), %rdi
	leaq	.LC0(%rip), %rsi
	call	system__assertions__raise_assert_failure@PLT
	.cfi_endproc
.LFE19:
	.size	ricemath_finite_fields_codes__no_value_error, .-ricemath_finite_fields_codes__no_value_error
	.section	.rodata.str1.8
	.align 8
.LC9:
	.string	"failed precondition from ricemath_finite_fields_codes.ads:82"
	.text
	.align 2
	.globl	ricemath_finite_fields_codes__overflow_error
	.type	ricemath_finite_fields_codes__overflow_error, @function
ricemath_finite_fields_codes__overflow_error:
.LFB20:
	.cfi_startproc
	pushq	%rbx
	.cfi_def_cfa_offset 16
	.cfi_offset 3, -16
	subq	$192, %rsp
	.cfi_def_cfa_offset 208
	movslq	(%rdx), %rax
	addq	$79, %rax
	movslq	4(%rdx), %rcx
	cmpq	%rcx, %rax
	jl	.L96
	movq	%rdi, %rbx
	movq	%rsp, %rdi
	call	ricemath_finite_fields_codes__to_text
	movdqa	(%rsp), %xmm0
	movups	%xmm0, 104(%rsp)
	movdqa	16(%rsp), %xmm1
	movups	%xmm1, 120(%rsp)
	movdqa	32(%rsp), %xmm2
	movups	%xmm2, 136(%rsp)
	movdqa	48(%rsp), %xmm3
	movups	%xmm3, 152(%rsp)
	movdqa	64(%rsp), %xmm4
	movups	%xmm4, 168(%rsp)
	movl	80(%rsp), %eax
	movl	%eax, 184(%rsp)
	movb	$5, 96(%rsp)
	movdqa	96(%rsp), %xmm5
	movups	%xmm5, (%rbx)
	movdqa	112(%rsp), %xmm6
	movups	%xmm6, 16(%rbx)
	movdqa	128(%rsp), %xmm7
	movups	%xmm7, 32(%rbx)
	movdqa	144(%rsp), %xmm0
	movups	%xmm0, 48(%rbx)
	movdqa	160(%rsp), %xmm1
	movups	%xmm1, 64(%rbx)
	movdqa	176(%rsp), %xmm2
	movups	%xmm2, 80(%rbx)
	movq	%rbx, %rax
	addq	$192, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 16
	popq	%rbx
	.cfi_def_cfa_offset 8
	ret
.L96:
	.cfi_restore_state
	leaq	.LC9(%rip), %rdi
	leaq	.LC0(%rip), %rsi
	call	system__assertions__raise_assert_failure@PLT
	.cfi_endproc
.LFE20:
	.size	ricemath_finite_fields_codes__overflow_error, .-ricemath_finite_fields_codes__overflow_error
	.section	.rodata.str1.8
	.align 8
.LC10:
	.string	"failed postcondition from ricemath_finite_fields_codes.ads:69"
	.section	.rodata
	.align 8
.LC2:
	.long	1
	.long	20
	.align 8
.LC1:
	.long	1
	.long	61
	.text
	.align 2
	.globl	ricemath_finite_fields_codes__message
	.type	ricemath_finite_fields_codes__message, @function
ricemath_finite_fields_codes__message:
.LFB21:
	.cfi_startproc
	pushq	%r15
	.cfi_def_cfa_offset 16
	.cfi_offset 15, -16
	pushq	%r14
	.cfi_def_cfa_offset 24
	.cfi_offset 14, -24
	pushq	%r13
	.cfi_def_cfa_offset 32
	.cfi_offset 13, -32
	pushq	%r12
	.cfi_def_cfa_offset 40
	.cfi_offset 12, -40
	pushq	%rbp
	.cfi_def_cfa_offset 48
	.cfi_offset 6, -48
	pushq	%rbx
	.cfi_def_cfa_offset 56
	.cfi_offset 3, -56
	subq	$72, %rsp
	.cfi_def_cfa_offset 128
	movzbl	(%rdi), %eax
	cmpb	$6, %al
	ja	.L178
	movq	%rdi, %rbp
	cmpb	$5, %al
	ja	.L99
	movzbl	%al, %eax
	leaq	.L101(%rip), %rdx
	movslq	(%rdx,%rax,4), %rax
	addq	%rdx, %rax
	jmp	*%rax
	.section	.rodata
	.align 4
	.align 4
.L101:
	.long	.L106-.L101
	.long	.L105-.L101
	.long	.L104-.L101
	.long	.L103-.L101
	.long	.L102-.L101
	.long	.L100-.L101
	.text
.L178:
	movl	$34, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L106:
	movl	$4, %esi
	movl	$8, %edi
	call	system__secondary_stack__ss_allocate@PLT
	movq	%rax, %rbx
	movl	$1, (%rax)
	movl	$0, 4(%rax)
	leaq	8(%rax), %rax
	movq	%rax, 8(%rsp)
.L107:
	movl	(%rbx), %ecx
	movl	4(%rbx), %edx
	testl	%edx, %edx
	movl	$0, %eax
	cmovle	%edx, %eax
	cmpl	%eax, %ecx
	jle	.L179
	movzbl	0(%rbp), %eax
	cmpb	$6, %al
	ja	.L180
	cmpl	%edx, %ecx
	setle	%dl
	testb	%al, %al
	setne	%al
	cmpb	%al, %dl
	jne	.L181
	movq	8(%rsp), %rax
	movq	%rbx, %rdx
	addq	$72, %rsp
	.cfi_remember_state
	.cfi_def_cfa_offset 56
	popq	%rbx
	.cfi_def_cfa_offset 48
	popq	%rbp
	.cfi_def_cfa_offset 40
	popq	%r12
	.cfi_def_cfa_offset 32
	popq	%r13
	.cfi_def_cfa_offset 24
	popq	%r14
	.cfi_def_cfa_offset 16
	popq	%r15
	.cfi_def_cfa_offset 8
	ret
.L105:
	.cfi_restore_state
	movl	8(%rdi), %ebx
	cmpl	$80, %ebx
	ja	.L182
	testl	%ebx, %ebx
	movl	$0, %eax
	cmovs	%eax, %ebx
	movslq	%ebx, %rdi
	addq	$11, %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movq	%rax, %rsi
	movq	%rax, %r14
	movl	$1, (%rax)
	movl	8(%rbp), %eax
	movl	%eax, 4(%rsi)
	leaq	8(%rsi), %rax
	movq	%rax, 16(%rsp)
	leaq	12(%rbp), %rdx
	cmpl	$64, %ebx
	jnb	.L109
	testb	$32, %bl
	jne	.L183
	testb	$16, %bl
	jne	.L184
	testb	$8, %bl
	jne	.L185
	testb	$4, %bl
	jne	.L186
	testl	%ebx, %ebx
	je	.L110
	movzbl	12(%rbp), %eax
	movb	%al, 8(%rsi)
	testb	$2, %bl
	jne	.L187
.L110:
	movl	92(%rbp), %eax
	cmpl	$80, %eax
	ja	.L188
	testl	%eax, %eax
	movl	$0, %edx
	movl	%edx, %ebx
	cmovns	%eax, %ebx
	movslq	%ebx, %rdi
	addq	$11, %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movl	$1, (%rax)
	movl	92(%rbp), %ecx
	movl	%ecx, 4(%rax)
	leaq	8(%rax), %rsi
	movq	%rsi, 24(%rsp)
	leaq	96(%rbp), %rsi
	cmpl	$64, %ebx
	jnb	.L119
	testb	$32, %bl
	jne	.L189
	testb	$16, %bl
	jne	.L190
	testb	$8, %bl
	jne	.L191
	testb	$4, %bl
	jne	.L192
	testl	%ebx, %ebx
	je	.L120
	movzbl	96(%rbp), %edx
	movb	%dl, 8(%rax)
	testb	$2, %bl
	jne	.L193
.L120:
	movl	4(%r14), %esi
	movl	(%r14), %eax
	movl	%esi, %edx
	subl	%eax, %edx
	addl	$1, %edx
	cmpl	%eax, %esi
	movl	$0, %eax
	cmovge	%edx, %eax
	movl	%eax, %r14d
	leal	16(%rax), %r13d
	testl	%ecx, %ecx
	movl	$0, %eax
	cmovns	%ecx, %eax
	leal	(%rax,%r13), %r15d
	movslq	%r15d, %r12
	leaq	11(%r12), %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movq	%rax, %rbx
	movl	$1, (%rax)
	movl	%r15d, 4(%rax)
	leaq	8(%rax), %rax
	movq	%rax, 8(%rsp)
	movabsq	$2334106421097295465, %rax
	movq	%rax, 8(%rbx)
	movabsq	$2338623232261300324, %rax
	movq	%rax, 14(%rbx)
	leaq	22(%rbx), %rdi
	leal	14(%r14), %edx
	movl	$14, %eax
	cmpl	%eax, %edx
	cmovl	%eax, %edx
	movslq	%edx, %rdx
	subq	$14, %rdx
	movq	16(%rsp), %rsi
	call	memcpy@PLT
	leal	15(%r14), %eax
	cltq
	movw	$8250, 7(%rbx,%rax)
	movl	$0, %edx
	leal	17(%r14), %ecx
	movslq	%ecx, %rcx
	movq	%r12, %rax
	subq	%rcx, %rax
	addq	$1, %rax
	cmpl	%r15d, %r13d
	cmovl	%rax, %rdx
	movslq	%r14d, %rax
	leaq	24(%rbx,%rax), %rdi
	movq	24(%rsp), %rsi
	call	memcpy@PLT
	jmp	.L107
.L182:
	movl	$34, %esi
	leaq	.LC3(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L183:
	movdqu	12(%rbp), %xmm0
	movups	%xmm0, 8(%rsi)
	movdqu	16(%rdx), %xmm0
	movq	16(%rsp), %rax
	movups	%xmm0, 16(%rax)
	movl	%ebx, %ebx
	leaq	32(%rax,%rbx), %rax
	leaq	32(%rdx,%rbx), %rdx
	movdqu	-64(%rdx), %xmm0
	movups	%xmm0, -64(%rax)
	movdqu	-48(%rdx), %xmm0
	movups	%xmm0, -48(%rax)
	jmp	.L110
.L184:
	movdqu	12(%rbp), %xmm0
	movups	%xmm0, 8(%rsi)
	movl	%ebx, %ebx
	movdqu	-16(%rdx,%rbx), %xmm0
	movq	16(%rsp), %rax
	movups	%xmm0, -16(%rax,%rbx)
	jmp	.L110
.L185:
	movq	12(%rbp), %rax
	movq	%rax, 8(%rsi)
	movl	%ebx, %ebx
	movq	-8(%rdx,%rbx), %rax
	movq	16(%rsp), %rcx
	movq	%rax, -8(%rcx,%rbx)
	jmp	.L110
.L186:
	movl	12(%rbp), %eax
	movl	%eax, 8(%rsi)
	movl	%ebx, %ebx
	movl	-4(%rdx,%rbx), %eax
	movq	16(%rsp), %rcx
	movl	%eax, -4(%rcx,%rbx)
	jmp	.L110
.L187:
	movl	%ebx, %ebx
	movzwl	-2(%rdx,%rbx), %eax
	movq	16(%rsp), %rsi
	movw	%ax, -2(%rsi,%rbx)
	jmp	.L110
.L109:
	movl	%ebx, %eax
	movq	16(%rsp), %rsi
	leaq	(%rsi,%rax), %rcx
	addq	%rdx, %rax
	movdqu	-64(%rax), %xmm0
	movups	%xmm0, -64(%rcx)
	movdqu	-48(%rax), %xmm0
	movups	%xmm0, -48(%rcx)
	movdqu	-32(%rax), %xmm0
	movups	%xmm0, -32(%rcx)
	movdqu	-16(%rax), %xmm0
	movups	%xmm0, -16(%rcx)
	subl	$1, %ebx
	cmpl	$64, %ebx
	jb	.L110
	andl	$-64, %ebx
	movl	$0, %ecx
.L116:
	movl	%ecx, %eax
	movdqu	(%rdx,%rax), %xmm3
	movdqu	16(%rdx,%rax), %xmm2
	movdqu	32(%rdx,%rax), %xmm1
	movdqu	48(%rdx,%rax), %xmm0
	movq	16(%rsp), %rsi
	movups	%xmm3, (%rsi,%rax)
	movups	%xmm2, 16(%rsi,%rax)
	movups	%xmm1, 32(%rsi,%rax)
	movups	%xmm0, 48(%rsi,%rax)
	addl	$64, %ecx
	cmpl	%ebx, %ecx
	jb	.L116
	jmp	.L110
.L188:
	movl	$34, %esi
	leaq	.LC3(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L189:
	movdqu	96(%rbp), %xmm0
	movups	%xmm0, 8(%rax)
	movdqu	16(%rsi), %xmm0
	movq	24(%rsp), %rdi
	movups	%xmm0, 16(%rdi)
	movl	%ebx, %eax
	leaq	32(%rdi,%rax), %rdx
	leaq	32(%rsi,%rax), %rax
	movdqu	-64(%rax), %xmm0
	movups	%xmm0, -64(%rdx)
	movdqu	-48(%rax), %xmm0
	movups	%xmm0, -48(%rdx)
	jmp	.L120
.L190:
	movdqu	96(%rbp), %xmm0
	movups	%xmm0, 8(%rax)
	movl	%ebx, %eax
	movdqu	-16(%rsi,%rax), %xmm0
	movq	24(%rsp), %rsi
	movups	%xmm0, -16(%rsi,%rax)
	jmp	.L120
.L191:
	movq	96(%rbp), %rdx
	movq	%rdx, 8(%rax)
	movl	%ebx, %eax
	movq	-8(%rsi,%rax), %rdx
	movq	24(%rsp), %rsi
	movq	%rdx, -8(%rsi,%rax)
	jmp	.L120
.L192:
	movl	96(%rbp), %edx
	movl	%edx, 8(%rax)
	movl	%ebx, %eax
	movl	-4(%rsi,%rax), %edx
	movq	24(%rsp), %rsi
	movl	%edx, -4(%rsi,%rax)
	jmp	.L120
.L193:
	movl	%ebx, %eax
	movzwl	-2(%rsi,%rax), %edx
	movq	24(%rsp), %rsi
	movw	%dx, -2(%rsi,%rax)
	jmp	.L120
.L119:
	movl	%ebx, %edx
	movq	24(%rsp), %rax
	addq	%rdx, %rax
	addq	%rsi, %rdx
	movdqu	-64(%rdx), %xmm0
	movups	%xmm0, -64(%rax)
	movdqu	-48(%rdx), %xmm0
	movups	%xmm0, -48(%rax)
	movdqu	-32(%rdx), %xmm0
	movups	%xmm0, -32(%rax)
	movdqu	-16(%rdx), %xmm0
	movups	%xmm0, -16(%rax)
	leal	-1(%rbx), %eax
	cmpl	$64, %eax
	jb	.L120
	andl	$-64, %eax
	movl	$0, %edi
.L126:
	movl	%edi, %edx
	movdqu	(%rsi,%rdx), %xmm3
	movdqu	16(%rsi,%rdx), %xmm2
	movdqu	32(%rsi,%rdx), %xmm1
	movdqu	48(%rsi,%rdx), %xmm0
	movq	24(%rsp), %rbx
	movups	%xmm3, (%rbx,%rdx)
	movups	%xmm2, 16(%rbx,%rdx)
	movups	%xmm1, 32(%rbx,%rdx)
	movups	%xmm0, 48(%rbx,%rdx)
	addl	$64, %edi
	cmpl	%eax, %edi
	jb	.L126
	jmp	.L120
.L104:
	movq	96(%rdi), %rax
	testq	%rax, %rax
	js	.L194
	leaq	32(%rsp), %rsi
	leaq	.LC2(%rip), %rdx
	movq	%rax, %rdi
	call	system__img_lli__impl__image_integer@PLT
	movl	%eax, %r14d
	movl	8(%rbp), %ebx
	cmpl	$80, %ebx
	ja	.L195
	testl	%ebx, %ebx
	movl	$0, %eax
	cmovs	%eax, %ebx
	movslq	%ebx, %rdi
	addq	$11, %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movq	%rax, %rsi
	movq	%rax, %r15
	movl	$1, (%rax)
	movl	8(%rbp), %eax
	movl	%eax, 4(%rsi)
	leaq	8(%rsi), %rax
	movq	%rax, 16(%rsp)
	leaq	12(%rbp), %rdx
	cmpl	$64, %ebx
	jnb	.L132
	testb	$32, %bl
	jne	.L196
	testb	$16, %bl
	jne	.L197
	testb	$8, %bl
	jne	.L198
	testb	$4, %bl
	jne	.L199
	testl	%ebx, %ebx
	je	.L133
	movzbl	12(%rbp), %eax
	movb	%al, 8(%rsi)
	testb	$2, %bl
	jne	.L200
.L133:
	leaq	32(%rsp), %rdx
	movl	$1, 56(%rsp)
	movl	%r14d, 60(%rsp)
	leaq	56(%rsp), %rax
	xchgq	%rdx, %rax
	movq	%rax, %rdi
	movq	%rdx, %rsi
	movl	$0, %edx
	call	ada__strings__fixed__trim@PLT
	movq	%rax, 24(%rsp)
	movl	4(%r15), %esi
	movl	(%r15), %ecx
	movl	%esi, %eax
	subl	%ecx, %eax
	addl	$1, %eax
	cmpl	%ecx, %esi
	movl	$0, %ecx
	cmovge	%eax, %ecx
	movl	%ecx, %r14d
	leal	7(%rcx), %r12d
	leal	22(%rcx), %r13d
	movl	4(%rdx), %ecx
	movl	(%rdx), %edx
	movl	%ecx, %eax
	subl	%edx, %eax
	addl	$1, %eax
	cmpl	%edx, %ecx
	movl	$0, %edx
	cmovl	%edx, %eax
	leal	0(%r13,%rax), %r15d
	leal	15(%r15), %ecx
	movl	%ecx, 8(%rsp)
	movslq	%ecx, %rdi
	addq	$11, %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movq	%rax, %rbx
	movl	$1, (%rax)
	movl	8(%rsp), %ecx
	movl	%ecx, 4(%rax)
	leaq	8(%rax), %rcx
	movq	%rcx, 8(%rsp)
	movl	$1886680431, 8(%rax)
	movl	$544503152, 11(%rax)
	leaq	15(%rax), %rdi
	movl	$7, %eax
	cmpl	%eax, %r12d
	movl	%r12d, %edx
	cmovl	%eax, %edx
	movslq	%edx, %rdx
	subq	$7, %rdx
	movq	16(%rsp), %rsi
	call	memcpy@PLT
	leal	8(%r14), %eax
	cltq
	movabsq	$2337209276179900704, %rcx
	movq	%rcx, 7(%rbx,%rax)
	movabsq	$2322296592707121952, %rcx
	movq	%rcx, 14(%rbx,%rax)
	movl	$0, %edx
	leal	23(%r14), %ecx
	movslq	%ecx, %rcx
	movl	$1, %eax
	subq	%rcx, %rax
	movslq	%r15d, %rcx
	addq	%rcx, %rax
	cmpl	%r15d, %r13d
	cmovl	%rax, %rdx
	movslq	%r14d, %rax
	leaq	30(%rbx,%rax), %rdi
	movq	24(%rsp), %rsi
	call	memcpy@PLT
	leal	1(%r15), %eax
	cltq
	movabsq	$8315168227310069024, %rsi
	movq	%rsi, 7(%rbx,%rax)
	movabsq	$7234298763096760435, %rcx
	movq	%rcx, 14(%rbx,%rax)
	jmp	.L107
.L194:
	movl	$44, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L195:
	movl	$34, %esi
	leaq	.LC3(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L196:
	movdqu	12(%rbp), %xmm0
	movups	%xmm0, 8(%rsi)
	movdqu	16(%rdx), %xmm0
	movq	16(%rsp), %rax
	movups	%xmm0, 16(%rax)
	movl	%ebx, %ebx
	leaq	32(%rax,%rbx), %rax
	leaq	32(%rdx,%rbx), %rdx
	movdqu	-64(%rdx), %xmm0
	movups	%xmm0, -64(%rax)
	movdqu	-48(%rdx), %xmm0
	movups	%xmm0, -48(%rax)
	jmp	.L133
.L197:
	movdqu	12(%rbp), %xmm0
	movups	%xmm0, 8(%rsi)
	movl	%ebx, %ebx
	movdqu	-16(%rdx,%rbx), %xmm0
	movq	16(%rsp), %rax
	movups	%xmm0, -16(%rax,%rbx)
	jmp	.L133
.L198:
	movq	12(%rbp), %rax
	movq	%rax, 8(%rsi)
	movl	%ebx, %ebx
	movq	-8(%rdx,%rbx), %rax
	movq	16(%rsp), %rcx
	movq	%rax, -8(%rcx,%rbx)
	jmp	.L133
.L199:
	movl	12(%rbp), %eax
	movl	%eax, 8(%rsi)
	movl	%ebx, %ebx
	movl	-4(%rdx,%rbx), %eax
	movq	16(%rsp), %rcx
	movl	%eax, -4(%rcx,%rbx)
	jmp	.L133
.L200:
	movl	%ebx, %ebx
	movzwl	-2(%rdx,%rbx), %eax
	movq	16(%rsp), %rsi
	movw	%ax, -2(%rsi,%rbx)
	jmp	.L133
.L132:
	movl	%ebx, %eax
	movq	16(%rsp), %rsi
	leaq	(%rsi,%rax), %rcx
	addq	%rdx, %rax
	movdqu	-64(%rax), %xmm0
	movups	%xmm0, -64(%rcx)
	movdqu	-48(%rax), %xmm0
	movups	%xmm0, -48(%rcx)
	movdqu	-32(%rax), %xmm0
	movups	%xmm0, -32(%rcx)
	movdqu	-16(%rax), %xmm0
	movups	%xmm0, -16(%rcx)
	subl	$1, %ebx
	cmpl	$64, %ebx
	jb	.L133
	andl	$-64, %ebx
	movl	$0, %ecx
.L139:
	movl	%ecx, %eax
	movdqu	(%rdx,%rax), %xmm3
	movdqu	16(%rdx,%rax), %xmm2
	movdqu	32(%rdx,%rax), %xmm1
	movdqu	48(%rdx,%rax), %xmm0
	movq	16(%rsp), %rsi
	movups	%xmm3, (%rsi,%rax)
	movups	%xmm2, 16(%rsi,%rax)
	movups	%xmm1, 32(%rsi,%rax)
	movups	%xmm0, 48(%rsi,%rax)
	addl	$64, %ecx
	cmpl	%ebx, %ecx
	jb	.L139
	jmp	.L133
.L103:
	movl	$4, %esi
	movl	$20, %edi
	call	system__secondary_stack__ss_allocate@PLT
	movq	%rax, %rbx
	movl	$1, (%rax)
	movl	$10, 4(%rax)
	movabsq	$8243124909553774446, %rax
	movq	%rax, 8(%rbx)
	movw	$25971, 16(%rbx)
	leaq	8(%rbx), %rax
	movq	%rax, 8(%rsp)
	jmp	.L107
.L102:
	movl	8(%rdi), %eax
	cmpl	$80, %eax
	ja	.L201
	testl	%eax, %eax
	movl	$0, %edx
	movl	%edx, %ebx
	cmovns	%eax, %ebx
	movslq	%ebx, %rdi
	addq	$11, %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movl	$1, (%rax)
	movl	8(%rbp), %edx
	movl	%edx, 4(%rax)
	leaq	8(%rax), %rcx
	movq	%rcx, %r14
	leaq	12(%rbp), %rsi
	cmpl	$64, %ebx
	jnb	.L145
	testb	$32, %bl
	jne	.L202
	testb	$16, %bl
	jne	.L203
	testb	$8, %bl
	jne	.L204
	testb	$4, %bl
	jne	.L205
	testl	%ebx, %ebx
	je	.L146
	movzbl	12(%rbp), %ecx
	movb	%cl, 8(%rax)
	testb	$2, %bl
	jne	.L206
.L146:
	testl	%edx, %edx
	movl	$0, %eax
	cmovs	%eax, %edx
	leal	10(%rdx), %r15d
	movslq	%r15d, %rdi
	addq	$11, %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movq	%rax, %rbx
	movl	$1, (%rax)
	movl	%r15d, 4(%rax)
	leaq	8(%rax), %rax
	movq	%rax, 8(%rsp)
	movabsq	$7310868735955332974, %rax
	movq	%rax, 8(%rbx)
	movw	$8250, 16(%rbx)
	leaq	18(%rbx), %rdi
	movl	$10, %eax
	cmpl	%eax, %r15d
	cmovl	%eax, %r15d
	movslq	%r15d, %rdx
	subq	$10, %rdx
	movq	%r14, %rsi
	call	memcpy@PLT
	jmp	.L107
.L201:
	movl	$34, %esi
	leaq	.LC3(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L202:
	movdqu	12(%rbp), %xmm0
	movups	%xmm0, 8(%rax)
	movdqu	16(%rsi), %xmm0
	movups	%xmm0, 24(%rax)
	movl	%ebx, %eax
	leaq	32(%rcx,%rax), %rcx
	leaq	32(%rsi,%rax), %rax
	movdqu	-64(%rax), %xmm0
	movups	%xmm0, -64(%rcx)
	movdqu	-48(%rax), %xmm0
	movups	%xmm0, -48(%rcx)
	jmp	.L146
.L203:
	movdqu	12(%rbp), %xmm0
	movups	%xmm0, 8(%rax)
	movl	%ebx, %eax
	movdqu	-16(%rsi,%rax), %xmm0
	movups	%xmm0, -16(%rcx,%rax)
	jmp	.L146
.L204:
	movq	12(%rbp), %rcx
	movq	%rcx, 8(%rax)
	movl	%ebx, %eax
	movq	-8(%rsi,%rax), %rcx
	movq	%rcx, -8(%r14,%rax)
	jmp	.L146
.L205:
	movl	12(%rbp), %ecx
	movl	%ecx, 8(%rax)
	movl	%ebx, %eax
	movl	-4(%rsi,%rax), %ecx
	movl	%ecx, -4(%r14,%rax)
	jmp	.L146
.L206:
	movl	%ebx, %eax
	movzwl	-2(%rsi,%rax), %ecx
	movw	%cx, -2(%r14,%rax)
	jmp	.L146
.L145:
	movl	%ebx, %eax
	addq	%rax, %rcx
	addq	%rsi, %rax
	movdqu	-64(%rax), %xmm0
	movups	%xmm0, -64(%rcx)
	movdqu	-48(%rax), %xmm0
	movups	%xmm0, -48(%rcx)
	movdqu	-32(%rax), %xmm0
	movups	%xmm0, -32(%rcx)
	movdqu	-16(%rax), %xmm0
	movups	%xmm0, -16(%rcx)
	leal	-1(%rbx), %eax
	cmpl	$64, %eax
	jb	.L146
	andl	$-64, %eax
	movl	$0, %edi
.L152:
	movl	%edi, %ecx
	movdqu	(%rsi,%rcx), %xmm3
	movdqu	16(%rsi,%rcx), %xmm2
	movdqu	32(%rsi,%rcx), %xmm1
	movdqu	48(%rsi,%rcx), %xmm0
	movups	%xmm3, (%r14,%rcx)
	movups	%xmm2, 16(%r14,%rcx)
	movups	%xmm1, 32(%r14,%rcx)
	movups	%xmm0, 48(%r14,%rcx)
	addl	$64, %edi
	cmpl	%eax, %edi
	jb	.L152
	jmp	.L146
.L100:
	movl	8(%rdi), %eax
	cmpl	$80, %eax
	ja	.L207
	testl	%eax, %eax
	movl	$0, %edx
	movl	%edx, %ebx
	cmovns	%eax, %ebx
	movslq	%ebx, %rdi
	addq	$11, %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movl	$1, (%rax)
	movl	8(%rbp), %edx
	movl	%edx, 4(%rax)
	leaq	8(%rax), %rsi
	movq	%rsi, %r14
	leaq	12(%rbp), %rsi
	cmpl	$64, %ebx
	jnb	.L155
	testb	$32, %bl
	jne	.L208
	testb	$16, %bl
	jne	.L209
	testb	$8, %bl
	jne	.L210
	testb	$4, %bl
	jne	.L211
	testl	%ebx, %ebx
	je	.L156
	movzbl	12(%rbp), %ecx
	movb	%cl, 8(%rax)
	testb	$2, %bl
	jne	.L212
.L156:
	testl	%edx, %edx
	movl	$0, %eax
	cmovs	%eax, %edx
	leal	10(%rdx), %r15d
	movslq	%r15d, %rdi
	addq	$11, %rdi
	andq	$-4, %rdi
	movl	$4, %esi
	call	system__secondary_stack__ss_allocate@PLT
	movq	%rax, %rbx
	movl	$1, (%rax)
	movl	%r15d, 4(%rax)
	leaq	8(%rax), %rax
	movq	%rax, 8(%rsp)
	movabsq	$8606216600190023279, %rax
	movq	%rax, 8(%rbx)
	movw	$8250, 16(%rbx)
	leaq	18(%rbx), %rdi
	movl	$10, %eax
	cmpl	%eax, %r15d
	cmovl	%eax, %r15d
	movslq	%r15d, %rdx
	subq	$10, %rdx
	movq	%r14, %rsi
	call	memcpy@PLT
	jmp	.L107
.L207:
	movl	$34, %esi
	leaq	.LC3(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L208:
	movdqu	12(%rbp), %xmm0
	movups	%xmm0, 8(%rax)
	movdqu	16(%rsi), %xmm0
	movups	%xmm0, 16(%r14)
	movl	%ebx, %eax
	leaq	32(%r14,%rax), %rcx
	leaq	32(%rsi,%rax), %rax
	movdqu	-64(%rax), %xmm0
	movups	%xmm0, -64(%rcx)
	movdqu	-48(%rax), %xmm0
	movups	%xmm0, -48(%rcx)
	jmp	.L156
.L209:
	movdqu	12(%rbp), %xmm0
	movups	%xmm0, 8(%rax)
	movl	%ebx, %eax
	movdqu	-16(%rsi,%rax), %xmm0
	movups	%xmm0, -16(%r14,%rax)
	jmp	.L156
.L210:
	movq	12(%rbp), %rcx
	movq	%rcx, 8(%rax)
	movl	%ebx, %eax
	movq	-8(%rsi,%rax), %rcx
	movq	%rcx, -8(%r14,%rax)
	jmp	.L156
.L211:
	movl	12(%rbp), %ecx
	movl	%ecx, 8(%rax)
	movl	%ebx, %eax
	movl	-4(%rsi,%rax), %ecx
	movl	%ecx, -4(%r14,%rax)
	jmp	.L156
.L212:
	movl	%ebx, %eax
	movzwl	-2(%rsi,%rax), %ecx
	movw	%cx, -2(%r14,%rax)
	jmp	.L156
.L155:
	movl	%ebx, %eax
	movq	%r14, %rcx
	addq	%rax, %rcx
	addq	%rsi, %rax
	movdqu	-64(%rax), %xmm0
	movups	%xmm0, -64(%rcx)
	movdqu	-48(%rax), %xmm0
	movups	%xmm0, -48(%rcx)
	movdqu	-32(%rax), %xmm0
	movups	%xmm0, -32(%rcx)
	movdqu	-16(%rax), %xmm0
	movups	%xmm0, -16(%rcx)
	leal	-1(%rbx), %eax
	cmpl	$64, %eax
	jb	.L156
	andl	$-64, %eax
	movl	$0, %edi
.L162:
	movl	%edi, %ecx
	movdqu	(%rsi,%rcx), %xmm3
	movdqu	16(%rsi,%rcx), %xmm2
	movdqu	32(%rsi,%rcx), %xmm1
	movdqu	48(%rsi,%rcx), %xmm0
	movups	%xmm3, (%r14,%rcx)
	movups	%xmm2, 16(%r14,%rcx)
	movups	%xmm1, 32(%r14,%rcx)
	movups	%xmm0, 48(%r14,%rcx)
	addl	$64, %edi
	cmpl	%eax, %edi
	jb	.L162
	jmp	.L156
.L99:
	movl	$4, %esi
	movl	$48, %edi
	call	system__secondary_stack__ss_allocate@PLT
	movq	%rax, %rbx
	movl	$1, (%rax)
	movl	$40, 4(%rax)
	movabsq	$8603393092728418158, %rax
	movabsq	$7526756837608419951, %rdx
	movq	%rax, 8(%rbx)
	movq	%rdx, 16(%rbx)
	movabsq	$7142820508308893289, %rax
	movabsq	$8028075781017203311, %rdx
	movq	%rax, 24(%rbx)
	movq	%rdx, 32(%rbx)
	movabsq	$8319671766489374830, %rax
	movq	%rax, 40(%rbx)
	leaq	8(%rbx), %rax
	movq	%rax, 8(%rsp)
	jmp	.L107
.L179:
	movl	$32, %esi
	leaq	.LC5(%rip), %rdi
	call	__gnat_rcheck_CE_Range_Check@PLT
.L180:
	movl	$69, %esi
	leaq	.LC3(%rip), %rdi
	call	__gnat_rcheck_CE_Invalid_Data@PLT
.L181:
	leaq	.LC10(%rip), %rdi
	leaq	.LC1(%rip), %rsi
	call	system__assertions__raise_assert_failure@PLT
	.cfi_endproc
.LFE21:
	.size	ricemath_finite_fields_codes__message, .-ricemath_finite_fields_codes__message
	.section	.rodata
	.align 16
	.type	status_kindG.1, @object
	.size	status_kindG.1, 16
status_kindG.1:
	.byte	0
	.byte	0
	.byte	0
	.byte	0
	.byte	2
	.byte	0
	.byte	4
	.byte	0
	.byte	3
	.byte	0
	.byte	0
	.byte	0
	.byte	2
	.byte	1
	.byte	0
	.byte	2
	.globl	ricemath_finite_fields_codes__status_kindN
	.align 8
	.type	ricemath_finite_fields_codes__status_kindN, @object
	.size	ricemath_finite_fields_codes__status_kindN, 8
ricemath_finite_fields_codes__status_kindN:
	.byte	1
	.byte	3
	.byte	16
	.byte	32
	.byte	42
	.byte	50
	.byte	58
	.byte	74
	.globl	ricemath_finite_fields_codes__status_kindS
	.align 32
	.type	ricemath_finite_fields_codes__status_kindS, @object
	.size	ricemath_finite_fields_codes__status_kindS, 73
ricemath_finite_fields_codes__status_kindS:
	.ascii	"OKINVALID_INPUTBUFFER_TOO_SMALLNO_INVERSENO_VALUEOVERFLOWDEC"
	.ascii	"ODING_FAILURE"
	.globl	ricemath_finite_fields_codes__version
	.align 8
	.type	ricemath_finite_fields_codes__version, @object
	.size	ricemath_finite_fields_codes__version, 8
ricemath_finite_fields_codes__version:
	.ascii	"0.1.1"
	.zero	3
	.globl	ricemath_finite_fields_codes_E
	.data
	.align 2
	.type	ricemath_finite_fields_codes_E, @object
	.size	ricemath_finite_fields_codes_E, 2
ricemath_finite_fields_codes_E:
	.zero	2
	.ident	"GCC: (GNAT-FSF-builds) 16.1.0"
	.section	.note.GNU-stack,"",@progbits
