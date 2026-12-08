
qualification/metadata/target/probe-bins/reference:     file format elf64-x86-64


Disassembly of section .text:

0000000000010990 <native_feature_probe::main>:
   10990:	push   %rbp
   10991:	push   %r15
   10993:	push   %r14
   10995:	push   %r13
   10997:	push   %r12
   10999:	push   %rbx
   1099a:	sub    $0x388,%rsp
   109a1:	mov    0x43400(%rip),%rax        # 53da8 <std::sys::args::unix::imp::ARGV>
   109a8:	mov    %rax,0x18(%rsp)
   109ad:	test   %rax,%rax
   109b0:	je     10b09 <native_feature_probe::main+0x179>
   109b6:	movabs $0x555555555555555,%rax
   109c0:	mov    0x433d9(%rip),%r12        # 53da0 <std::sys::args::unix::imp::ARGC>
   109c7:	cmp    %rax,%r12
   109ca:	jbe    109d1 <native_feature_probe::main+0x41>
   109cc:	call   13660 <alloc::raw_vec::capacity_overflow>
   109d1:	test   %r12,%r12
   109d4:	je     10b09 <native_feature_probe::main+0x179>
   109da:	lea    0x0(,%r12,8),%rax
   109e2:	lock incq 0x4336e(%rip)        # 53d58 <native_feature_probe::ALLOCS>
   109ea:	lea    (%rax,%rax,2),%r15
   109ee:	lock add %r15,0x4335a(%rip)        # 53d50 <native_feature_probe::BYTES>
   109f6:	mov    %r15,%rdi
   109f9:	call   *0x417c1(%rip)        # 521c0 <malloc@GLIBC_2.2.5>
   109ff:	test   %rax,%rax
   10a02:	je     12346 <native_feature_probe::main+0x19b6>
   10a08:	mov    %rax,%rbx
   10a0b:	mov    %r12,0x180(%rsp)
   10a13:	mov    %rax,0x188(%rsp)
   10a1b:	movq   $0x0,0x190(%rsp)
   10a27:	mov    $0x2,%r14d
   10a2d:	xor    %ebp,%ebp
   10a2f:	mov    %r12,0x10(%rsp)
   10a34:	jmp    10a80 <native_feature_probe::main+0xf0>
   10a36:	cs nopw 0x0(%rax,%rax,1)
   10a40:	lea    0x180(%rsp),%rdi
   10a48:	call   3fcd0 <<alloc::raw_vec::RawVec<gimli::read::unit::AttributeValue<gimli::read::endian_slice::EndianSlice<gimli::endianity::LittleEndian>, usize>>>::grow_one>
   10a4d:	mov    0x188(%rsp),%rbx
   10a55:	inc    %rbp
   10a58:	mov    %r15,-0x10(%rbx,%r14,8)
   10a5d:	mov    %r12,-0x8(%rbx,%r14,8)
   10a62:	mov    %r15,(%rbx,%r14,8)
   10a66:	mov    %rbp,0x190(%rsp)
   10a6e:	add    $0x3,%r14
   10a72:	mov    0x10(%rsp),%r12
   10a77:	cmp    %rbp,%r12
   10a7a:	je     1170d <native_feature_probe::main+0xd7d>
   10a80:	mov    0x18(%rsp),%rax
   10a85:	mov    (%rax,%rbp,8),%r13
   10a89:	test   %r13,%r13
   10a8c:	je     11710 <native_feature_probe::main+0xd80>
   10a92:	mov    %r13,%rdi
   10a95:	call   *0x4172d(%rip)        # 521c8 <strlen@GLIBC_2.2.5>
   10a9b:	mov    %rax,%r15
   10a9e:	test   %rax,%rax
   10aa1:	je     10af0 <native_feature_probe::main+0x160>
   10aa3:	lock incq 0x432ad(%rip)        # 53d58 <native_feature_probe::ALLOCS>
   10aab:	lock add %r15,0x4329d(%rip)        # 53d50 <native_feature_probe::BYTES>
   10ab3:	mov    %r15,%rdi
   10ab6:	call   *0x41704(%rip)        # 521c0 <malloc@GLIBC_2.2.5>
   10abc:	test   %rax,%rax
   10abf:	je     122a9 <native_feature_probe::main+0x1919>
   10ac5:	mov    %rax,%r12
   10ac8:	mov    %rax,%rdi
   10acb:	mov    %r13,%rsi
   10ace:	mov    %r15,%rdx
   10ad1:	call   *0x416f9(%rip)        # 521d0 <memcpy@GLIBC_2.14>
   10ad7:	cmp    0x180(%rsp),%rbp
   10adf:	jne    10a55 <native_feature_probe::main+0xc5>
   10ae5:	jmp    10a40 <native_feature_probe::main+0xb0>
   10aea:	nopw   0x0(%rax,%rax,1)
   10af0:	mov    $0x1,%r12d
   10af6:	cmp    0x180(%rsp),%rbp
   10afe:	jne    10a55 <native_feature_probe::main+0xc5>
   10b04:	jmp    10a40 <native_feature_probe::main+0xb0>
   10b09:	mov    $0x8,%ebx
   10b0e:	xor    %ebp,%ebp
   10b10:	xor    %ecx,%ecx
   10b12:	lea    0x0(,%rbp,8),%rax
   10b1a:	lea    (%rax,%rax,2),%r12
   10b1e:	lea    (%rbx,%r12,1),%rax
   10b22:	test   %rbp,%rbp
   10b25:	mov    $0x18,%r15d
   10b2b:	cmove  %rbp,%r15
   10b2f:	lea    (%rbx,%r15,1),%rdx
   10b33:	xor    %r14d,%r14d
   10b36:	mov    %rbx,0x180(%rsp)
   10b3e:	mov    %rcx,0x10(%rsp)
   10b43:	mov    %rcx,0x190(%rsp)
   10b4b:	mov    %rax,0x198(%rsp)
   10b53:	mov    %rdx,0x188(%rsp)
   10b5b:	test   %rbp,%rbp
   10b5e:	setne  %al
   10b61:	je     1228c <native_feature_probe::main+0x18fc>
   10b67:	mov    %al,%r14b
   10b6a:	lea    0x8(%rbx),%rbp
   10b6e:	mov    0x41643(%rip),%r13        # 521b8 <free@GLIBC_2.2.5>
   10b75:	jmp    10b89 <native_feature_probe::main+0x1f9>
   10b77:	nopw   0x0(%rax,%rax,1)
   10b80:	add    $0x18,%rbp
   10b84:	dec    %r14
   10b87:	je     10b99 <native_feature_probe::main+0x209>
   10b89:	cmpq   $0x0,-0x8(%rbp)
   10b8e:	je     10b80 <native_feature_probe::main+0x1f0>
   10b90:	mov    0x0(%rbp),%rdi
   10b94:	call   *%r13
   10b97:	jmp    10b80 <native_feature_probe::main+0x1f0>
   10b99:	cmp    %r12,%r15
   10b9c:	je     1228c <native_feature_probe::main+0x18fc>
   10ba2:	lea    (%rbx,%r15,1),%rcx
   10ba6:	lea    0x18(%rcx),%rax
   10baa:	mov    %rax,0x188(%rsp)
   10bb2:	mov    (%rcx),%rax
   10bb5:	mov    %rax,0xb0(%rsp)
   10bbd:	cmp    $0xffffffffffffffff,%rax
   10bc1:	je     1228c <native_feature_probe::main+0x18fc>
   10bc7:	lea    (%rbx,%r15,1),%rcx
   10bcb:	mov    0x8(%rcx),%rax
   10bcf:	mov    %rax,0x18(%rsp)
   10bd4:	mov    0x10(%rcx),%rbp
   10bd8:	lea    0x18(%r15),%rcx
   10bdc:	mov    %r12,%rax
   10bdf:	sub    %rcx,%rax
   10be2:	movabs $0xaaaaaaaaaaaaaaab,%rdx
   10bec:	mul    %rdx
   10bef:	cmp    %rcx,%r12
   10bf2:	jne    10c8c <native_feature_probe::main+0x2fc>
   10bf8:	cmpq   $0x0,0x10(%rsp)
   10bfe:	je     10c09 <native_feature_probe::main+0x279>
   10c00:	mov    %rbx,%rdi
   10c03:	call   *0x415af(%rip)        # 521b8 <free@GLIBC_2.2.5>
   10c09:	lea    0x180(%rsp),%rdi
   10c11:	mov    0x18(%rsp),%r14
   10c16:	mov    %r14,%rsi
   10c19:	mov    %rbp,%rdx
   10c1c:	call   4ede0 <std::fs::read::inner>
   10c21:	mov    0x180(%rsp),%r13
   10c29:	cmp    $0xffffffffffffffff,%r13
   10c2d:	je     1219d <native_feature_probe::main+0x180d>
   10c33:	mov    0x188(%rsp),%r12
   10c3b:	mov    0x190(%rsp),%rcx
   10c43:	cmp    $0x11,%rcx
   10c47:	jb     122bb <native_feature_probe::main+0x192b>
   10c4d:	movabs $0x69732e64696353,%rax
   10c57:	cmp    %rax,(%r12)
   10c5b:	jne    122bf <native_feature_probe::main+0x192f>
   10c61:	movzwl 0x8(%r12),%edx
   10c67:	mov    %edx,%eax
   10c69:	rol    $0x8,%ax
   10c6d:	lea    -0x12c(%rax),%esi
   10c73:	cmp    $0x64,%si
   10c77:	jae    10cbc <native_feature_probe::main+0x32c>
   10c79:	movaps -0xc6e0(%rip),%xmm0        # 45a0 <GCC_except_table421+0x1dc>
   10c80:	mov    $0x2e,%edi
   10c85:	mov    $0x80,%edx
   10c8a:	jmp    10cdc <native_feature_probe::main+0x34c>
   10c8c:	mov    %rdx,%r14
   10c8f:	shr    $0x4,%r14
   10c93:	add    %rbx,%r15
   10c96:	add    $0x20,%r15
   10c9a:	jmp    10cad <native_feature_probe::main+0x31d>
   10c9c:	nopl   0x0(%rax)
   10ca0:	add    $0x18,%r15
   10ca4:	dec    %r14
   10ca7:	je     10bf8 <native_feature_probe::main+0x268>
   10cad:	cmpq   $0x0,-0x8(%r15)
   10cb2:	je     10ca0 <native_feature_probe::main+0x310>
   10cb4:	mov    (%r15),%rdi
   10cb7:	call   *%r13
   10cba:	jmp    10ca0 <native_feature_probe::main+0x310>
   10cbc:	movzwl %dx,%edx
   10cbf:	cmp    $0x9001,%edx
   10cc5:	jne    122f9 <native_feature_probe::main+0x1969>
   10ccb:	movaps -0xc852(%rip),%xmm0        # 4480 <GCC_except_table421+0xbc>
   10cd2:	mov    $0x2f,%edi
   10cd7:	mov    $0xb6,%edx
   10cdc:	xor    %esi,%esi
   10cde:	cmp    %rcx,%rdx
   10ce1:	ja     122fc <native_feature_probe::main+0x196c>
   10ce7:	movzbl 0xe(%r12),%r8d
   10ced:	shl    $0x10,%r8d
   10cf1:	movzbl 0xf(%r12),%r9d
   10cf7:	shl    $0x8,%r9d
   10cfb:	or     %r8d,%r9d
   10cfe:	movzbl 0x10(%r12),%r8d
   10d04:	or     %r9,%r8
   10d07:	imul   %rdi,%r8
   10d0b:	lea    (%r8,%rdx,1),%rdi
   10d0f:	cmp    %rcx,%rdi
   10d12:	ja     122fc <native_feature_probe::main+0x196c>
   10d18:	add    %r12,%rdx
   10d1b:	mov    %rdx,0x280(%rsp)
   10d23:	mov    %r8,0x288(%rsp)
   10d2b:	mov    %r12,0x290(%rsp)
   10d33:	movups %xmm0,0x298(%rsp)
   10d3b:	mov    %ax,0x2a8(%rsp)
   10d43:	test   %rbp,%rbp
   10d46:	je     10d51 <native_feature_probe::main+0x3c1>
   10d48:	cmpb   $0x2f,(%r14)
   10d4c:	sete   %al
   10d4f:	jmp    10d53 <native_feature_probe::main+0x3c3>
   10d51:	xor    %eax,%eax
   10d53:	mov    %r14,0x180(%rsp)
   10d5b:	mov    %rbp,0x188(%rsp)
   10d63:	movb   $0xff,0x190(%rsp)
   10d6b:	mov    %al,0x1ba(%rsp)
   10d72:	movw   $0x201,0x1b8(%rsp)
   10d7c:	lea    0xc0(%rsp),%rdi
   10d84:	lea    0x180(%rsp),%rsi
   10d8c:	call   29b10 <<std::path::Components as core::iter::traits::double_ended::DoubleEndedIterator>::next_back>
   10d91:	movzbl 0xc0(%rsp),%eax
   10d99:	cmp    $0xff,%al
   10d9b:	je     10e37 <native_feature_probe::main+0x4a7>
   10da1:	cmp    $0x9,%al
   10da3:	jne    10e37 <native_feature_probe::main+0x4a7>
   10da9:	mov    0xc8(%rsp),%rcx
   10db1:	mov    0xd0(%rsp),%rax
   10db9:	cmp    $0x2,%rax
   10dbd:	jne    10dc6 <native_feature_probe::main+0x436>
   10dbf:	cmpw   $0x2e2e,(%rcx)
   10dc4:	je     10e37 <native_feature_probe::main+0x4a7>
   10dc6:	mov    %rax,%rsi
   10dc9:	nopl   0x0(%rax)
   10dd0:	test   %rsi,%rsi
   10dd3:	je     10e37 <native_feature_probe::main+0x4a7>
   10dd5:	mov    %rsi,%rdx
   10dd8:	dec    %rsi
   10ddb:	cmpb   $0x2e,-0x1(%rcx,%rdx,1)
   10de0:	jne    10dd0 <native_feature_probe::main+0x440>
   10de2:	test   %rsi,%rsi
   10de5:	je     10e37 <native_feature_probe::main+0x4a7>
   10de7:	sub    %rdx,%rax
   10dea:	mov    %rbp,%rsi
   10ded:	sub    %rax,%rsi
   10df0:	jb     12276 <native_feature_probe::main+0x18e6>
   10df6:	lea    0x3(%rsi),%rbx
   10dfa:	mov    %rsi,%rbp
   10dfd:	test   %rbx,%rbx
   10e00:	js     10e40 <native_feature_probe::main+0x4b0>
   10e02:	je     10e4a <native_feature_probe::main+0x4ba>
   10e04:	lock incq 0x42f4c(%rip)        # 53d58 <native_feature_probe::ALLOCS>
   10e0c:	lock add %rbx,0x42f3c(%rip)        # 53d50 <native_feature_probe::BYTES>
   10e14:	mov    %rbx,%rdi
   10e17:	call   *0x413a3(%rip)        # 521c0 <malloc@GLIBC_2.2.5>
   10e1d:	mov    %rax,%rdi
   10e20:	test   %rax,%rax
   10e23:	jne    10e4f <native_feature_probe::main+0x4bf>
   10e25:	mov    $0x1,%edi
   10e2a:	mov    %rbx,%rsi
   10e2d:	call   13524 <alloc::raw_vec::handle_error>
   10e32:	jmp    1237f <native_feature_probe::main+0x19ef>
   10e37:	lea    0x4(%rbp),%rbx
   10e3b:	test   %rbx,%rbx
   10e3e:	jns    10e02 <native_feature_probe::main+0x472>
   10e40:	call   13660 <alloc::raw_vec::capacity_overflow>
   10e45:	jmp    1237f <native_feature_probe::main+0x19ef>
   10e4a:	mov    $0x1,%edi
   10e4f:	mov    %rbx,0x180(%rsp)
   10e57:	mov    %rdi,0x188(%rsp)
   10e5f:	movq   $0x0,0x190(%rsp)
   10e6b:	cmp    %rbx,%rbp
   10e6e:	mov    %r12,0x8(%rsp)
   10e73:	mov    %r13,0x20(%rsp)
   10e78:	ja     121fd <native_feature_probe::main+0x186d>
   10e7e:	xor    %ebx,%ebx
   10e80:	test   %rbp,%rbp
   10e83:	je     10e94 <native_feature_probe::main+0x504>
   10e85:	add    %rbx,%rdi
   10e88:	mov    %r14,%rsi
   10e8b:	mov    %rbp,%rdx
   10e8e:	call   *0x4133c(%rip)        # 521d0 <memcpy@GLIBC_2.14>
   10e94:	add    %rbp,%rbx
   10e97:	mov    %rbx,0x190(%rsp)
   10e9f:	lea    -0x982d(%rip),%rsi        # 7679 <GCC_except_table421+0x32b5>
   10ea6:	lea    0x180(%rsp),%rdi
   10eae:	mov    $0x3,%edx
   10eb3:	call   45120 <<std::path::PathBuf>::_set_extension>
   10eb8:	mov    0x180(%rsp),%r14
   10ec0:	mov    0x188(%rsp),%r15
   10ec8:	mov    0x190(%rsp),%rdx
   10ed0:	lea    0x180(%rsp),%rdi
   10ed8:	mov    %r15,%rsi
   10edb:	call   4ede0 <std::fs::read::inner>
   10ee0:	test   %r14,%r14
   10ee3:	je     10eee <native_feature_probe::main+0x55e>
   10ee5:	mov    %r15,%rdi
   10ee8:	call   *0x412ca(%rip)        # 521b8 <free@GLIBC_2.2.5>
   10eee:	mov    0x180(%rsp),%rcx
   10ef6:	cmp    $0xffffffffffffffff,%rcx
   10efa:	je     1222f <native_feature_probe::main+0x189f>
   10f00:	mov    0x188(%rsp),%rdx
   10f08:	mov    0x190(%rsp),%rsi
   10f10:	cmp    $0x24,%rsi
   10f14:	mov    %rdx,0x28(%rsp)
   10f19:	mov    %rcx,0x50(%rsp)
   10f1e:	jb     1232d <native_feature_probe::main+0x199d>
   10f24:	movabs $0x6e732e64696353,%rax
   10f2e:	cmp    %rax,(%rdx)
   10f31:	jne    12339 <native_feature_probe::main+0x19a9>
   10f37:	xorps  %xmm0,%xmm0
   10f3a:	movups %xmm0,0xd0(%rsp)
   10f42:	movups %xmm0,0x100(%rsp)
   10f4a:	movups %xmm0,0x130(%rsp)
   10f52:	movups %xmm0,0x160(%rsp)
   10f5a:	movups %xmm0,0xe8(%rsp)
   10f62:	movups %xmm0,0x118(%rsp)
   10f6a:	movups %xmm0,0x148(%rsp)
   10f72:	movq   $0x0,0xc0(%rsp)
   10f7e:	movq   $0x1,0xc8(%rsp)
   10f8a:	movq   $0x4,0xe0(%rsp)
   10f96:	movq   $0x1,0xf8(%rsp)
   10fa2:	movq   $0x4,0x110(%rsp)
   10fae:	movq   $0x1,0x128(%rsp)
   10fba:	movq   $0x4,0x140(%rsp)
   10fc6:	movq   $0x1,0x158(%rsp)
   10fd2:	movq   $0x4,0x170(%rsp)
   10fde:	movq   $0x0,0x178(%rsp)
   10fea:	mov    $0x24,%ebx
   10fef:	xor    %edi,%edi
   10ff1:	mov    $0x3,%r8d
   10ff7:	xor    %r9d,%r9d
   10ffa:	mov    %rsi,0x30(%rsp)
   10fff:	lea    (%r9,%r9,2),%rax
   11003:	movzbl 0xc(%rdx,%rax,1),%r10d
   11009:	movzbl 0xd(%rdx,%rax,1),%r15d
   1100f:	movzbl 0xe(%rdx,%rax,1),%ebp
   11014:	movzbl 0x18(%rdx,%rax,1),%ecx
   11019:	cmp    $0x1,%r10d
   1101d:	mov    $0x3,%r11d
   11023:	sbb    $0x0,%r11
   11027:	xor    %r13d,%r13d
   1102a:	movzbl 0x19(%rdx,%rax,1),%eax
   1102f:	or     %cl,%al
   11031:	setne  %r13b
   11035:	inc    %r13
   11038:	test   %cl,%cl
   1103a:	cmovne %r8,%r13
   1103e:	lea    (%r11,%r13,1),%rcx
   11042:	inc    %rcx
   11045:	mov    %rsi,%rax
   11048:	sub    %rbx,%rax
   1104b:	mov    %rax,%rdx
   1104e:	shr    $0x20,%rdx
   11052:	je     1105b <native_feature_probe::main+0x6cb>
   11054:	xor    %edx,%edx
   11056:	div    %rcx
   11059:	jmp    1105f <native_feature_probe::main+0x6cf>
   1105b:	xor    %edx,%edx
   1105d:	div    %ecx
   1105f:	mov    %rbx,0x10(%rsp)
   11064:	mov    %r10d,%r14d
   11067:	shl    $0x10,%r14d
   1106b:	shl    $0x8,%r15d
   1106f:	mov    %rbp,0x78(%rsp)
   11074:	add    %r14d,%ebp
   11077:	or     %r15d,%ebp
   1107a:	cmp    %rbp,%rax
   1107d:	jb     116c5 <native_feature_probe::main+0xd35>
   11083:	mov    %r11,0x60(%rsp)
   11088:	lea    (%rsp,%rdi,1),%r11
   1108c:	add    $0xc0,%r11
   11093:	mov    0x18(%r11),%rsi
   11097:	mov    0x28(%r11),%rbx
   1109b:	mov    %rsi,%rax
   1109e:	sub    %rbx,%rax
   110a1:	cmp    %rbp,%rax
   110a4:	mov    %rdi,0x88(%rsp)
   110ac:	mov    %r9,0x80(%rsp)
   110b4:	mov    %r10d,0x58(%rsp)
   110b9:	mov    %r13,0x38(%rsp)
   110be:	jb     113c1 <native_feature_probe::main+0xa31>
   110c4:	mov    %rsi,%r12
   110c7:	mov    %rbp,%r13
   110ca:	mov    %rbp,%r10
   110cd:	sub    %rbx,%r13
   110d0:	jbe    1118e <native_feature_probe::main+0x7fe>
   110d6:	sub    %rbx,%r12
   110d9:	mov    %rbx,%r10
   110dc:	cmp    %r12,%r13
   110df:	ja     116a6 <native_feature_probe::main+0xd16>
   110e5:	lea    (%r10,%r10,2),%rax
   110e9:	shl    $0x2,%rax
   110ed:	add    0x20(%r11),%rax
   110f1:	cmp    $0x2,%r13d
   110f5:	jb     11185 <native_feature_probe::main+0x7f5>
   110fb:	not    %rbx
   110fe:	add    %rbp,%rbx
   11101:	lea    -0x2(%r13),%rdx
   11105:	mov    %ebx,%ecx
   11107:	and    $0x7,%ecx
   1110a:	cmp    $0x7,%rdx
   1110e:	jb     11170 <native_feature_probe::main+0x7e0>
   11110:	and    $0xfffffffffffffff8,%rbx
   11114:	data16 data16 cs nopw 0x0(%rax,%rax,1)
   11120:	movl   $0x0,(%rax)
   11126:	movl   $0x0,0xc(%rax)
   1112d:	movl   $0x0,0x18(%rax)
   11134:	movl   $0x0,0x24(%rax)
   1113b:	movl   $0x0,0x30(%rax)
   11142:	movl   $0x0,0x3c(%rax)
   11149:	movl   $0x0,0x48(%rax)
   11150:	movl   $0x0,0x54(%rax)
   11157:	add    $0x60,%rax
   1115b:	add    $0xfffffffffffffff8,%rbx
   1115f:	jne    11120 <native_feature_probe::main+0x790>
   11161:	test   %rcx,%rcx
   11164:	je     1117f <native_feature_probe::main+0x7ef>
   11166:	cs nopw 0x0(%rax,%rax,1)
   11170:	movl   $0x0,(%rax)
   11176:	add    $0xc,%rax
   1117a:	dec    %rcx
   1117d:	jne    11170 <native_feature_probe::main+0x7e0>
   1117f:	add    %r13,%r10
   11182:	dec    %r10
   11185:	movl   $0x0,(%rax)
   1118b:	inc    %r10
   1118e:	mov    %r10,0x28(%r11)
   11192:	xorps  %xmm0,%xmm0
   11195:	movups %xmm0,0x26f(%rsp)
   1119d:	movaps %xmm0,0x260(%rsp)
   111a5:	movaps %xmm0,0x250(%rsp)
   111ad:	movaps %xmm0,0x240(%rsp)
   111b5:	movaps %xmm0,0x230(%rsp)
   111bd:	movaps %xmm0,0x220(%rsp)
   111c5:	movaps %xmm0,0x210(%rsp)
   111cd:	movaps %xmm0,0x200(%rsp)
   111d5:	movaps %xmm0,0x1f0(%rsp)
   111dd:	movaps %xmm0,0x1e0(%rsp)
   111e5:	movaps %xmm0,0x1d0(%rsp)
   111ed:	movaps %xmm0,0x1c0(%rsp)
   111f5:	movaps %xmm0,0x1b0(%rsp)
   111fd:	movaps %xmm0,0x1a0(%rsp)
   11205:	movaps %xmm0,0x190(%rsp)
   1120d:	movaps %xmm0,0x180(%rsp)
   11215:	test   %rbp,%rbp
   11218:	je     1137e <native_feature_probe::main+0x9ee>
   1121e:	mov    0x10(%rsp),%rsi
   11223:	mov    %rsi,%rax
   11226:	add    0x60(%rsp),%rax
   1122b:	setb   %cl
   1122e:	mov    0x30(%rsp),%r9
   11233:	cmp    %r9,%rax
   11236:	seta   %dl
   11239:	or     %cl,%dl
   1123b:	mov    0x8(%rsp),%r12
   11240:	jne    116c5 <native_feature_probe::main+0xd35>
   11246:	mov    0x28(%rsp),%r8
   1124b:	movzwl (%r8,%rsi,1),%ecx
   11250:	rol    $0x8,%cx
   11254:	movzwl %cx,%ecx
   11257:	mov    0x58(%rsp),%edx
   1125b:	test   %dl,%dl
   1125d:	je     1126a <native_feature_probe::main+0x8da>
   1125f:	movzbl 0x2(%r8,%rsi,1),%edx
   11265:	shl    $0x8,%ecx
   11268:	or     %edx,%ecx
   1126a:	mov    0x38(%rsp),%rdx
   1126f:	add    %rdx,%rax
   11272:	cmp    %r9,%rax
   11275:	jae    116c5 <native_feature_probe::main+0xd35>
   1127b:	mov    %ecx,%edi
   1127d:	cmp    %ebp,%edi
   1127f:	jae    12353 <native_feature_probe::main+0x19c3>
   11285:	cmp    %rdi,%r10
   11288:	jbe    1235b <native_feature_probe::main+0x19cb>
   1128e:	mov    0x20(%r11),%rcx
   11292:	lea    (%rdi,%rdi,2),%rsi
   11296:	mov    %rcx,0x70(%rsp)
   1129b:	mov    %rsi,0x2c0(%rsp)
   112a3:	cmpb   $0x0,(%rcx,%rsi,4)
   112a7:	jne    12353 <native_feature_probe::main+0x19c3>
   112ad:	lea    0x1(%rax),%rsi
   112b1:	movzbl (%r8,%rax,1),%ebx
   112b6:	movzbl %bl,%r13d
   112ba:	lea    (%rsi,%r13,1),%rcx
   112be:	cmp    %rax,%rcx
   112c1:	setbe  %al
   112c4:	mov    %rcx,0x10(%rsp)
   112c9:	cmp    %r9,%rcx
   112cc:	seta   %cl
   112cf:	or     %al,%cl
   112d1:	jne    116c5 <native_feature_probe::main+0xd35>
   112d7:	mov    %r10,0x68(%rsp)
   112dc:	add    %r8,%rsi
   112df:	lea    0x180(%rsp),%rdi
   112e7:	mov    %r13,%rdx
   112ea:	mov    %r11,0x48(%rsp)
   112ef:	call   *0x40edb(%rip)        # 521d0 <memcpy@GLIBC_2.14>
   112f5:	mov    0x48(%rsp),%r10
   112fa:	mov    0x10(%r10),%r12
   112fe:	mov    %r12,%rax
   11301:	shr    $0x20,%rax
   11305:	jne    12381 <native_feature_probe::main+0x19f1>
   1130b:	mov    (%r10),%rsi
   1130e:	mov    %rsi,%rax
   11311:	sub    %r12,%rax
   11314:	cmp    %r13,%rax
   11317:	mov    %r13,%rdx
   1131a:	jb     1161c <native_feature_probe::main+0xc8c>
   11320:	test   %bl,%bl
   11322:	je     11344 <native_feature_probe::main+0x9b4>
   11324:	mov    0x8(%r10),%rdi
   11328:	add    %r12,%rdi
   1132b:	lea    0x180(%rsp),%rsi
   11333:	mov    %rdx,%r13
   11336:	call   *0x40e94(%rip)        # 521d0 <memcpy@GLIBC_2.14>
   1133c:	mov    %r13,%rdx
   1133f:	mov    0x48(%rsp),%r10
   11344:	or     %r14d,%r15d
   11347:	or     0x78(%rsp),%r15d
   1134c:	mov    0x70(%rsp),%rax
   11351:	mov    0x2c0(%rsp),%rcx
   11359:	lea    (%rax,%rcx,4),%rax
   1135d:	mov    %r12,%rcx
   11360:	add    %rdx,%rcx
   11363:	mov    %rcx,0x10(%r10)
   11367:	movl   $0x1,(%rax)
   1136d:	mov    %r12d,0x4(%rax)
   11371:	mov    %bl,0x8(%rax)
   11374:	cmp    $0x1,%r15d
   11378:	jne    11425 <native_feature_probe::main+0xa95>
   1137e:	mov    0x8(%rsp),%r12
   11383:	mov    0x10(%rsp),%rbx
   11388:	mov    0x88(%rsp),%rdi
   11390:	add    $0x30,%rdi
   11394:	mov    0x80(%rsp),%r9
   1139c:	inc    %r9
   1139f:	cmp    $0xc0,%rdi
   113a6:	mov    0x28(%rsp),%rdx
   113ab:	mov    0x30(%rsp),%rsi
   113b0:	mov    $0x3,%r8d
   113b6:	jne    10fff <native_feature_probe::main+0x66f>
   113bc:	jmp    11725 <native_feature_probe::main+0xd95>
   113c1:	mov    %rbx,%r12
   113c4:	add    %rbp,%r12
   113c7:	jb     122e7 <native_feature_probe::main+0x1957>
   113cd:	mov    0x20(%r11),%rdx
   113d1:	mov    $0x4,%r8d
   113d7:	mov    $0xc,%r9d
   113dd:	lea    0x180(%rsp),%rdi
   113e5:	mov    %r12,%rcx
   113e8:	mov    %r11,%r13
   113eb:	call   12600 <<alloc::raw_vec::RawVecInner>::finish_grow>
   113f0:	cmpl   $0x1,0x180(%rsp)
   113f8:	je     122e7 <native_feature_probe::main+0x1957>
   113fe:	mov    0x188(%rsp),%rax
   11406:	mov    %rax,0x20(%r13)
   1140a:	mov    %r12,0x18(%r13)
   1140e:	mov    %r13,%r11
   11411:	mov    %rbp,%r13
   11414:	mov    %rbp,%r10
   11417:	sub    %rbx,%r13
   1141a:	ja     110d6 <native_feature_probe::main+0x746>
   11420:	jmp    1118e <native_feature_probe::main+0x7fe>
   11425:	lea    -0x1(%rbp),%r14
   11429:	mov    0x8(%rsp),%r12
   1142e:	mov    0x10(%rsp),%rbx
   11433:	mov    %rbx,%rsi
   11436:	add    0x60(%rsp),%rsi
   1143b:	setb   %al
   1143e:	cmp    0x30(%rsp),%rsi
   11443:	seta   %cl
   11446:	or     %al,%cl
   11448:	jne    116c5 <native_feature_probe::main+0xd35>
   1144e:	mov    0x28(%rsp),%rdi
   11453:	movzwl (%rdi,%rbx,1),%eax
   11457:	rol    $0x8,%ax
   1145b:	movzwl %ax,%ecx
   1145e:	cmpb   $0x0,0x58(%rsp)
   11463:	je     1146f <native_feature_probe::main+0xadf>
   11465:	movzbl 0x2(%rdi,%rbx,1),%eax
   1146a:	shl    $0x8,%ecx
   1146d:	or     %eax,%ecx
   1146f:	add    0x38(%rsp),%rsi
   11474:	mov    0x30(%rsp),%rdi
   11479:	cmp    %rdi,%rsi
   1147c:	jae    116c5 <native_feature_probe::main+0xd35>
   11482:	lea    0x1(%rsi),%rax
   11486:	cmp    %rdi,%rax
   11489:	jae    116c5 <native_feature_probe::main+0xd35>
   1148f:	mov    0x28(%rsp),%rax
   11494:	movzbl (%rax,%rsi,1),%r15d
   11499:	movzbl 0x1(%rax,%rsi,1),%eax
   1149e:	cmp    %r15b,%al
   114a1:	ja     12353 <native_feature_probe::main+0x19c3>
   114a7:	mov    %ecx,%edi
   114a9:	cmp    %ebp,%edi
   114ab:	jae    12353 <native_feature_probe::main+0x19c3>
   114b1:	cmp    %rax,%rdx
   114b4:	jb     12353 <native_feature_probe::main+0x19c3>
   114ba:	cmp    %rdi,0x68(%rsp)
   114bf:	jbe    12360 <native_feature_probe::main+0x19d0>
   114c5:	mov    0x20(%r10),%r9
   114c9:	lea    (%rdi,%rdi,2),%rbx
   114cd:	cmpb   $0x0,(%r9,%rbx,4)
   114d2:	jne    12353 <native_feature_probe::main+0x19c3>
   114d8:	movzbl %r15b,%r8d
   114dc:	add    $0x2,%rsi
   114e0:	mov    %r8,%rdx
   114e3:	sub    %rax,%rdx
   114e6:	mov    %rsi,%rdi
   114e9:	add    %rdx,%rdi
   114ec:	setb   %cl
   114ef:	mov    %rdi,0x10(%rsp)
   114f4:	cmp    0x30(%rsp),%rdi
   114f9:	seta   %dil
   114fd:	or     %cl,%dil
   11500:	jne    116c5 <native_feature_probe::main+0xd35>
   11506:	mov    %r9,0x78(%rsp)
   1150b:	mov    %r8,%r13
   1150e:	lea    (%rsp,%rax,1),%rdi
   11512:	add    $0x180,%rdi
   11519:	add    0x28(%rsp),%rsi
   1151e:	call   *0x40cac(%rip)        # 521d0 <memcpy@GLIBC_2.14>
   11524:	mov    0x48(%rsp),%r10
   11529:	mov    0x10(%r10),%r12
   1152d:	mov    %r12,%rax
   11530:	shr    $0x20,%rax
   11534:	jne    12381 <native_feature_probe::main+0x19f1>
   1153a:	mov    (%r10),%rsi
   1153d:	mov    %rsi,%rax
   11540:	sub    %r12,%rax
   11543:	mov    %r13,%rdx
   11546:	cmp    %r13,%rax
   11549:	jb     115a6 <native_feature_probe::main+0xc16>
   1154b:	test   %r15b,%r15b
   1154e:	je     1156d <native_feature_probe::main+0xbdd>
   11550:	mov    0x8(%r10),%rdi
   11554:	add    %r12,%rdi
   11557:	lea    0x180(%rsp),%rsi
   1155f:	call   *0x40c6b(%rip)        # 521d0 <memcpy@GLIBC_2.14>
   11565:	mov    %r13,%rdx
   11568:	mov    0x48(%rsp),%r10
   1156d:	mov    0x78(%rsp),%rax
   11572:	lea    (%rax,%rbx,4),%rax
   11576:	mov    %r12,%rcx
   11579:	add    %rdx,%rcx
   1157c:	mov    %rcx,0x10(%r10)
   11580:	movl   $0x1,(%rax)
   11586:	mov    %r12d,0x4(%rax)
   1158a:	mov    %r15b,0x8(%rax)
   1158e:	dec    %r14
   11591:	mov    0x8(%rsp),%r12
   11596:	mov    0x10(%rsp),%rbx
   1159b:	jne    11433 <native_feature_probe::main+0xaa3>
   115a1:	jmp    11388 <native_feature_probe::main+0x9f8>
   115a6:	lea    (%r12,%rdx,1),%rax
   115aa:	lea    (%rsi,%rsi,1),%rcx
   115ae:	cmp    %rcx,%rax
   115b1:	cmova  %rax,%rcx
   115b5:	cmp    $0x9,%rcx
   115b9:	mov    $0x8,%eax
   115be:	cmovb  %rax,%rcx
   115c2:	mov    0x8(%r10),%rdx
   115c6:	mov    $0x1,%r8d
   115cc:	mov    $0x1,%r9d
   115d2:	lea    0x2d0(%rsp),%rdi
   115da:	mov    %rcx,0x70(%rsp)
   115df:	call   12600 <<alloc::raw_vec::RawVecInner>::finish_grow>
   115e4:	cmpl   $0x1,0x2d0(%rsp)
   115ec:	je     12381 <native_feature_probe::main+0x19f1>
   115f2:	mov    0x2d8(%rsp),%rax
   115fa:	mov    0x48(%rsp),%r10
   115ff:	mov    %rax,0x8(%r10)
   11603:	mov    0x70(%rsp),%rax
   11608:	mov    %rax,(%r10)
   1160b:	mov    %r13,%rdx
   1160e:	test   %r15b,%r15b
   11611:	jne    11550 <native_feature_probe::main+0xbc0>
   11617:	jmp    1156d <native_feature_probe::main+0xbdd>
   1161c:	mov    %rdx,0x2b8(%rsp)
   11624:	lea    (%r12,%rdx,1),%rax
   11628:	lea    (%rsi,%rsi,1),%rcx
   1162c:	cmp    %rcx,%rax
   1162f:	cmova  %rax,%rcx
   11633:	cmp    $0x9,%rcx
   11637:	mov    $0x8,%eax
   1163c:	cmovb  %rax,%rcx
   11640:	mov    0x8(%r10),%rdx
   11644:	mov    $0x1,%r8d
   1164a:	mov    $0x1,%r9d
   11650:	lea    0x2d0(%rsp),%rdi
   11658:	mov    %rcx,0x2b0(%rsp)
   11660:	mov    %r10,%r13
   11663:	call   12600 <<alloc::raw_vec::RawVecInner>::finish_grow>
   11668:	cmpb   $0x0,0x2d0(%rsp)
   11670:	jne    12381 <native_feature_probe::main+0x19f1>
   11676:	mov    0x2d8(%rsp),%rax
   1167e:	mov    %rax,0x8(%r13)
   11682:	mov    0x2b0(%rsp),%rax
   1168a:	mov    %rax,0x0(%r13)
   1168e:	mov    %r13,%r10
   11691:	mov    0x2b8(%rsp),%rdx
   11699:	test   %bl,%bl
   1169b:	jne    11324 <native_feature_probe::main+0x994>
   116a1:	jmp    11344 <native_feature_probe::main+0x9b4>
   116a6:	lea    0x18(%r11),%rdi
   116aa:	mov    %rbx,%rsi
   116ad:	mov    %r13,%rdx
   116b0:	mov    %r11,%r12
   116b3:	call   10920 <<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>>
   116b8:	mov    0x28(%r12),%r10
   116bd:	mov    %r12,%r11
   116c0:	jmp    110e5 <native_feature_probe::main+0x755>
   116c5:	xor    %ebp,%ebp
   116c7:	mov    0x18(%rsp),%r14
   116cc:	lea    0xc0(%rsp),%rdi
   116d4:	call   10730 <core::ptr::drop_glue::<native_feature_probe::codec::Names>>
   116d9:	mov    %bpl,0x180(%rsp)
   116e1:	lea    -0x87a1(%rip),%rdi        # 8f47 <core::unicode::unicode_data::grapheme_extend::SHORT_OFFSET_RUNS+0x9fb>
   116e8:	lea    0x3ee89(%rip),%rcx        # 50578 <__frame_dummy_init_array_entry+0x168>
   116ef:	lea    0x3ed8a(%rip),%r8        # 50480 <__frame_dummy_init_array_entry+0x70>
   116f6:	lea    0x180(%rsp),%rdx
   116fe:	mov    $0x2b,%esi
   11703:	call   16780 <core::result::unwrap_failed>
   11708:	jmp    1237f <native_feature_probe::main+0x19ef>
   1170d:	mov    %r12,%rbp
   11710:	mov    0x180(%rsp),%rcx
   11718:	mov    0x188(%rsp),%rbx
   11720:	jmp    10b12 <native_feature_probe::main+0x182>
   11725:	mov    0xc0(%rsp),%rbx
   1172d:	movzbl 0xc8(%rsp),%ebp
   11735:	lea    0xc9(%rsp),%rsi
   1173d:	lea    0x2d0(%rsp),%rdi
   11745:	mov    $0xb7,%edx
   1174a:	call   *0x40a80(%rip)        # 521d0 <memcpy@GLIBC_2.14>
   11750:	cmp    $0xffffffffffffffff,%rbx
   11754:	je     1238e <native_feature_probe::main+0x19fe>
   1175a:	mov    %rbx,0x180(%rsp)
   11762:	mov    %bpl,0x188(%rsp)
   1176a:	lea    0x189(%rsp),%rdi
   11772:	lea    0x2d0(%rsp),%r14
   1177a:	mov    $0xb7,%edx
   1177f:	mov    %r14,%rsi
   11782:	call   *0x40a48(%rip)        # 521d0 <memcpy@GLIBC_2.14>
   11788:	cmpq   $0x0,0x50(%rsp)
   1178e:	je     1179b <native_feature_probe::main+0xe0b>
   11790:	mov    0x28(%rsp),%rdi
   11795:	call   *0x40a1d(%rip)        # 521b8 <free@GLIBC_2.2.5>
   1179b:	movq   $0x0,0xb8(%rsp)
   117a7:	mov    0x2a0(%rsp),%rsi
   117af:	test   %rsi,%rsi
   117b2:	mov    0x20(%rsp),%r13
   117b7:	je     12373 <native_feature_probe::main+0x19e3>
   117bd:	mov    0x288(%rsp),%rcx
   117c5:	mov    %rcx,%rax
   117c8:	or     %rsi,%rax
   117cb:	shr    $0x20,%rax
   117cf:	je     117de <native_feature_probe::main+0xe4e>
   117d1:	mov    %rcx,%rax
   117d4:	xor    %edx,%edx
   117d6:	div    %rsi
   117d9:	mov    %rax,%r15
   117dc:	jmp    117e7 <native_feature_probe::main+0xe57>
   117de:	mov    %ecx,%eax
   117e0:	xor    %edx,%edx
   117e2:	div    %esi
   117e4:	mov    %eax,%r15d
   117e7:	cmp    %rcx,%rsi
   117ea:	jbe    11e40 <native_feature_probe::main+0x14b0>
   117f0:	movq   $0x3e8,0x2c8(%rsp)
   117fc:	mov    %r15,0x2d0(%rsp)
   11804:	lea    0x2d0(%rsp),%rax
   1180c:	mov    %rax,0xc0(%rsp)
   11814:	lea    0x3335(%rip),%rcx        # 14b50 <<usize as core::fmt::Display>::fmt>
   1181b:	mov    %rcx,0xc8(%rsp)
   11823:	lea    0xb8(%rsp),%rax
   1182b:	mov    %rax,0xd0(%rsp)
   11833:	mov    %rcx,0xd8(%rsp)
   1183b:	lea    0x2c8(%rsp),%rax
   11843:	mov    %rax,0xe0(%rsp)
   1184b:	mov    %rcx,0xe8(%rsp)
   11853:	lea    -0xb598(%rip),%rdi        # 62c2 <GCC_except_table421+0x1efe>
   1185a:	lea    0xc0(%rsp),%rsi
   11862:	mov    0x8(%rsp),%r12
   11867:	call   4e3d0 <std::io::stdio::_print>
   1186c:	lea    0xc0(%rsp),%rbp
   11874:	lea    0x280(%rsp),%r14
   1187c:	lea    0x3ecbd(%rip),%rax        # 50540 <__frame_dummy_init_array_entry+0x130>
   11883:	mov    %rax,0x38(%rsp)
   11888:	xor    %eax,%eax
   1188a:	mov    %rax,0x90(%rsp)
   11892:	inc    %rax
   11895:	mov    %rax,0x50(%rsp)
   1189a:	xor    %edx,%edx
   1189c:	mov    0x90(%rsp),%r15
   118a4:	mov    %r15d,%eax
   118a7:	lea    (%r15,%rdx,1),%rcx
   118ab:	mov    %rdx,0x28(%rsp)
   118b0:	sub    %rdx,%r15
   118b3:	add    $0x2,%r15
   118b7:	test   $0x1,%al
   118b9:	cmove  %rcx,%r15
   118bd:	mov    %r15,%rax
   118c0:	movabs $0xaaaaaaaaaaaaaaab,%rcx
   118ca:	mul    %rcx
   118cd:	mov    %rdx,%rbx
   118d0:	mov    0x42481(%rip),%rax        # 53d58 <native_feature_probe::ALLOCS>
   118d7:	mov    %rax,0x58(%rsp)
   118dc:	mov    0x4246d(%rip),%rax        # 53d50 <native_feature_probe::BYTES>
   118e3:	mov    %rax,0x80(%rsp)
   118eb:	call   49bc0 <<std::sys::pal::unix::time::Timespec>::now>
   118f0:	mov    %rax,0x60(%rsp)
   118f5:	mov    %edx,0x88(%rsp)
   118fc:	mov    0x2a0(%rsp),%rsi
   11904:	test   %rsi,%rsi
   11907:	je     12373 <native_feature_probe::main+0x19e3>
   1190d:	mov    0x288(%rsp),%rcx
   11915:	mov    %rcx,%rax
   11918:	or     %rsi,%rax
   1191b:	shr    $0x20,%rax
   1191f:	je     1192e <native_feature_probe::main+0xf9e>
   11921:	mov    %rcx,%rax
   11924:	xor    %edx,%edx
   11926:	div    %rsi
   11929:	mov    %rax,%r12
   1192c:	jmp    11937 <native_feature_probe::main+0xfa7>
   1192e:	mov    %ecx,%eax
   11930:	xor    %edx,%edx
   11932:	div    %esi
   11934:	mov    %eax,%r12d
   11937:	shr    $1,%rbx
   1193a:	lea    (%rbx,%rbx,2),%rax
   1193e:	sub    %rax,%r15
   11941:	cmp    %rcx,%rsi
   11944:	jbe    11b25 <native_feature_probe::main+0x1195>
   1194a:	mov    $0x3e8,%eax
   1194f:	nop
   11950:	movq   $0x0,0xc0(%rsp)
   1195c:	dec    %rax
   1195f:	jne    11950 <native_feature_probe::main+0xfc0>
   11961:	movq   $0x0,0x10(%rsp)
   1196a:	mov    0x8(%rsp),%r12
   1196f:	mov    0x20(%rsp),%r13
   11974:	call   49bc0 <<std::sys::pal::unix::time::Timespec>::now>
   11979:	mov    %rax,0xa0(%rsp)
   11981:	mov    %edx,0xa8(%rsp)
   11988:	mov    0x60(%rsp),%rax
   1198d:	mov    %rax,0x2d0(%rsp)
   11995:	mov    0x88(%rsp),%eax
   1199c:	mov    %eax,0x2d8(%rsp)
   119a3:	mov    %rbp,%rdi
   119a6:	lea    0xa0(%rsp),%rsi
   119ae:	lea    0x2d0(%rsp),%rdx
   119b6:	call   49af0 <<std::sys::pal::unix::time::Timespec>::sub_timespec>
   119bb:	mov    $0x3b9aca00,%eax
   119c0:	mulq   0xc8(%rsp)
   119c8:	mov    0xd0(%rsp),%ecx
   119cf:	add    %rcx,%rax
   119d2:	adc    $0x0,%rdx
   119d6:	cmpb   $0x0,0xc0(%rsp)
   119de:	mov    $0x0,%ecx
   119e3:	cmovne %rcx,%rax
   119e7:	cmovne %rcx,%rdx
   119eb:	mov    0x42366(%rip),%rcx        # 53d58 <native_feature_probe::ALLOCS>
   119f2:	sub    0x58(%rsp),%rcx
   119f7:	mov    0x42352(%rip),%rsi        # 53d50 <native_feature_probe::BYTES>
   119fe:	sub    0x80(%rsp),%rsi
   11a06:	mov    %rdx,0x2d8(%rsp)
   11a0e:	mov    %rax,0x2d0(%rsp)
   11a16:	mov    %rcx,0x98(%rsp)
   11a1e:	mov    %rsi,0x40(%rsp)
   11a23:	mov    0x10(%rsp),%rax
   11a28:	mov    %rax,0xa0(%rsp)
   11a30:	mov    0x90(%rsp),%rax
   11a38:	or     0x28(%rsp),%rax
   11a3d:	je     11a50 <native_feature_probe::main+0x10c0>
   11a3f:	mov    $0x3,%esi
   11a44:	lea    -0x90ea(%rip),%rdi        # 8961 <core::unicode::unicode_data::grapheme_extend::SHORT_OFFSET_RUNS+0x415>
   11a4b:	call   4e3d0 <std::io::stdio::_print>
   11a50:	shl    $0x4,%r15
   11a54:	lea    0x3ea55(%rip),%rax        # 504b0 <__frame_dummy_init_array_entry+0xa0>
   11a5b:	add    %rax,%r15
   11a5e:	lea    0x90(%rsp),%rax
   11a66:	mov    %rax,0xc0(%rsp)
   11a6e:	lea    0x30db(%rip),%rcx        # 14b50 <<usize as core::fmt::Display>::fmt>
   11a75:	mov    %rcx,0xc8(%rsp)
   11a7d:	mov    %r15,0xd0(%rsp)
   11a85:	lea    0x1234(%rip),%rax        # 12cc0 <<&str as core::fmt::Display>::fmt>
   11a8c:	mov    %rax,0xd8(%rsp)
   11a94:	lea    0x2d0(%rsp),%rax
   11a9c:	mov    %rax,0xe0(%rsp)
   11aa4:	lea    0x5085(%rip),%rax        # 16b30 <<u128 as core::fmt::Display>::fmt>
   11aab:	mov    %rax,0xe8(%rsp)
   11ab3:	lea    0x98(%rsp),%rax
   11abb:	mov    %rax,0xf0(%rsp)
   11ac3:	mov    %rcx,0xf8(%rsp)
   11acb:	lea    0x40(%rsp),%rax
   11ad0:	mov    %rax,0x100(%rsp)
   11ad8:	mov    %rcx,0x108(%rsp)
   11ae0:	lea    0xa0(%rsp),%rax
   11ae8:	mov    %rax,0x110(%rsp)
   11af0:	lea    0x5b69(%rip),%rax        # 17660 <<u64 as core::fmt::Display>::fmt>
   11af7:	mov    %rax,0x118(%rsp)
   11aff:	lea    -0xa672(%rip),%rdi        # 7494 <GCC_except_table421+0x30d0>
   11b06:	mov    %rbp,%rsi
   11b09:	call   4e3d0 <std::io::stdio::_print>
   11b0e:	mov    0x28(%rsp),%rdx
   11b13:	inc    %rdx
   11b16:	cmp    $0x3,%rdx
   11b1a:	jne    1189c <native_feature_probe::main+0xf0c>
   11b20:	jmp    11ddb <native_feature_probe::main+0x144b>
   11b25:	movq   $0x0,0x10(%rsp)
   11b2e:	xor    %eax,%eax
   11b30:	jmp    11b50 <native_feature_probe::main+0x11c0>
   11b32:	mov    0x10(%rsp),%rax
   11b37:	mov    %rax,0xc0(%rsp)
   11b3f:	mov    0x30(%rsp),%rax
   11b44:	cmp    $0x3e8,%rax
   11b4a:	je     1196a <native_feature_probe::main+0xfda>
   11b50:	inc    %rax
   11b53:	mov    %rax,0x30(%rsp)
   11b58:	xor    %r13d,%r13d
   11b5b:	jmp    11b78 <native_feature_probe::main+0x11e8>
   11b5d:	mov    0x10(%rsp),%rax
   11b62:	add    %r13,%rax
   11b65:	inc    %rax
   11b68:	mov    %rax,0x10(%rsp)
   11b6d:	nopl   (%rax)
   11b70:	inc    %r13
   11b73:	cmp    %r12,%r13
   11b76:	jae    11b32 <native_feature_probe::main+0x11a2>
   11b78:	mov    %r14,0xc0(%rsp)
   11b80:	mov    0xc0(%rsp),%rcx
   11b88:	mov    0x20(%rcx),%rbx
   11b8c:	mov    %r13,%rax
   11b8f:	mul    %rbx
   11b92:	jo     1216a <native_feature_probe::main+0x17da>
   11b98:	mov    %rax,%rdx
   11b9b:	add    %rbx,%rdx
   11b9e:	jb     1216a <native_feature_probe::main+0x17da>
   11ba4:	cmp    0x8(%rcx),%rdx
   11ba8:	ja     1216a <native_feature_probe::main+0x17da>
   11bae:	add    (%rcx),%rax
   11bb1:	movzwl 0x28(%rcx),%ecx
   11bb5:	test   %r15,%r15
   11bb8:	je     11c50 <native_feature_probe::main+0x12c0>
   11bbe:	movzwl %cx,%ecx
   11bc1:	cmp    $0x1,%r15
   11bc5:	jne    11cd0 <native_feature_probe::main+0x1340>
   11bcb:	xor    %esi,%esi
   11bcd:	cmp    $0x190,%ecx
   11bd3:	sete   %sil
   11bd7:	lea    0x1c(%rsi),%rdi
   11bdb:	or     $0x1e,%rsi
   11bdf:	cmp    %rbx,%rsi
   11be2:	ja     12183 <native_feature_probe::main+0x17f3>
   11be8:	lea    0x4(%rdi),%rdx
   11bec:	cmp    %rbx,%rdx
   11bef:	ja     12195 <native_feature_probe::main+0x1805>
   11bf5:	xor    %edx,%edx
   11bf7:	cmp    $0x190,%ecx
   11bfd:	sete   %dl
   11c00:	testb  $0x8,0x7(%rax,%rdx,1)
   11c05:	jne    11b70 <native_feature_probe::main+0x11e0>
   11c0b:	movzwl (%rax,%rdi,1),%ecx
   11c0f:	rol    $0x8,%cx
   11c13:	add    $0xfffff830,%ecx
   11c19:	movzwl %cx,%ecx
   11c1c:	cmp    $0x7d0,%ecx
   11c22:	ja     11b70 <native_feature_probe::main+0x11e0>
   11c28:	movzwl (%rax,%rsi,1),%eax
   11c2c:	rol    $0x8,%ax
   11c30:	add    $0xfffff830,%eax
   11c35:	movzwl %ax,%eax
   11c38:	cmp    $0x7d1,%eax
   11c3d:	jb     11b5d <native_feature_probe::main+0x11cd>
   11c43:	jmp    11b70 <native_feature_probe::main+0x11e0>
   11c48:	nopl   0x0(%rax,%rax,1)
   11c50:	mov    %rbp,%rdi
   11c53:	mov    %rax,%rsi
   11c56:	mov    %rbx,%rdx
   11c59:	call   12760 <native_feature_probe::codec::decode_entry>
   11c5e:	testb  $0x8,0xcc(%rsp)
   11c66:	jne    11b70 <native_feature_probe::main+0x11e0>
   11c6c:	cmpb   $0x0,0xfd(%rsp)
   11c74:	jne    11b70 <native_feature_probe::main+0x11e0>
   11c7a:	cmpb   $0x0,0xfe(%rsp)
   11c82:	jne    11b70 <native_feature_probe::main+0x11e0>
   11c88:	mov    0xf4(%rsp),%eax
   11c8f:	mov    $0xfffff830,%ecx
   11c94:	add    %ecx,%eax
   11c96:	movzwl %ax,%eax
   11c99:	cmp    $0x7d1,%eax
   11c9e:	jae    11b70 <native_feature_probe::main+0x11e0>
   11ca4:	movzwl 0xf6(%rsp),%eax
   11cac:	add    $0xfffff830,%eax
   11cb1:	movzwl %ax,%eax
   11cb4:	cmp    $0x7d0,%eax
   11cb9:	jbe    11b5d <native_feature_probe::main+0x11cd>
   11cbf:	jmp    11b70 <native_feature_probe::main+0x11e0>
   11cc4:	data16 data16 cs nopw 0x0(%rax,%rax,1)
   11cd0:	mov    $0x6,%edi
   11cd5:	cmp    $0x190,%ecx
   11cdb:	jne    11cec <native_feature_probe::main+0x135c>
   11cdd:	mov    $0x7,%edi
   11ce2:	cmp    $0x7,%rbx
   11ce6:	jb     122c4 <native_feature_probe::main+0x1934>
   11cec:	lea    0x2(%rdi),%rsi
   11cf0:	cmp    %rbx,%rsi
   11cf3:	ja     1218c <native_feature_probe::main+0x17fc>
   11cf9:	testb  $0x8,0x1(%rax,%rdi,1)
   11cfe:	jne    11b70 <native_feature_probe::main+0x11e0>
   11d04:	xor    %esi,%esi
   11d06:	cmp    $0x190,%ecx
   11d0c:	sete   %sil
   11d10:	lea    0x1c(%rsi),%rdi
   11d14:	or     $0x1e,%rsi
   11d18:	cmp    %rbx,%rsi
   11d1b:	ja     12183 <native_feature_probe::main+0x17f3>
   11d21:	lea    0x4(%rdi),%rcx
   11d25:	cmp    %rbx,%rcx
   11d28:	ja     121d9 <native_feature_probe::main+0x1849>
   11d2e:	movzwl (%rax,%rdi,1),%ecx
   11d32:	rol    $0x8,%cx
   11d36:	movzwl %cx,%edx
   11d39:	and    $0xfff,%ecx
   11d3f:	cmp    $0x7000,%edx
   11d45:	setae  %dil
   11d49:	cmp    $0xfa1,%ecx
   11d4f:	setae  %r8b
   11d53:	or     %dil,%r8b
   11d56:	jne    11b70 <native_feature_probe::main+0x11e0>
   11d5c:	cmp    $0x1000,%edx
   11d62:	setb   %dl
   11d65:	test   %cx,%cx
   11d68:	setne  %dil
   11d6c:	and    %dl,%dil
   11d6f:	movzwl %cx,%ecx
   11d72:	cmp    $0x7d0,%ecx
   11d78:	setae  %cl
   11d7b:	and    %dil,%cl
   11d7e:	cmp    $0x1,%cl
   11d81:	jne    11b70 <native_feature_probe::main+0x11e0>
   11d87:	movzwl (%rax,%rsi,1),%eax
   11d8b:	rol    $0x8,%ax
   11d8f:	movzwl %ax,%ecx
   11d92:	and    $0xfff,%eax
   11d97:	cmp    $0x7000,%ecx
   11d9d:	setae  %dl
   11da0:	cmp    $0xfa1,%eax
   11da5:	setae  %sil
   11da9:	or     %dl,%sil
   11dac:	jne    11b70 <native_feature_probe::main+0x11e0>
   11db2:	cmp    $0x1000,%ecx
   11db8:	setb   %cl
   11dbb:	test   %ax,%ax
   11dbe:	setne  %dl
   11dc1:	and    %cl,%dl
   11dc3:	movzwl %ax,%eax
   11dc6:	cmp    $0x7d0,%eax
   11dcb:	setae  %al
   11dce:	test   %al,%dl
   11dd0:	jne    11b5d <native_feature_probe::main+0x11cd>
   11dd6:	jmp    11b70 <native_feature_probe::main+0x11e0>
   11ddb:	mov    0x50(%rsp),%rax
   11de0:	cmp    $0x3,%rax
   11de4:	jne    1188a <native_feature_probe::main+0xefa>
   11dea:	lea    -0xa775(%rip),%rdi        # 767c <GCC_except_table421+0x32b8>
   11df1:	mov    $0x7,%esi
   11df6:	call   4e3d0 <std::io::stdio::_print>
   11dfb:	lea    0x180(%rsp),%rdi
   11e03:	call   10730 <core::ptr::drop_glue::<native_feature_probe::codec::Names>>
   11e08:	test   %r13,%r13
   11e0b:	je     11e18 <native_feature_probe::main+0x1488>
   11e0d:	mov    0x8(%rsp),%rdi
   11e12:	call   *0x403a0(%rip)        # 521b8 <free@GLIBC_2.2.5>
   11e18:	cmpq   $0x0,0xb0(%rsp)
   11e21:	je     11e2e <native_feature_probe::main+0x149e>
   11e23:	mov    0x18(%rsp),%rdi
   11e28:	call   *0x4038a(%rip)        # 521b8 <free@GLIBC_2.2.5>
   11e2e:	add    $0x388,%rsp
   11e35:	pop    %rbx
   11e36:	pop    %r12
   11e38:	pop    %r13
   11e3a:	pop    %r14
   11e3c:	pop    %r15
   11e3e:	pop    %rbp
   11e3f:	ret
   11e40:	movq   $0x0,0x10(%rsp)
   11e49:	lea    0x3e690(%rip),%rax        # 504e0 <__frame_dummy_init_array_entry+0xd0>
   11e50:	mov    %rax,0x38(%rsp)
   11e55:	lea    0x3e69c(%rip),%rax        # 504f8 <__frame_dummy_init_array_entry+0xe8>
   11e5c:	mov    %rax,0x30(%rsp)
   11e61:	lea    0x40(%rsp),%rax
   11e66:	mov    %rax,0x28(%rsp)
   11e6b:	xor    %ebp,%ebp
   11e6d:	mov    %rbp,0xa0(%rsp)
   11e75:	mov    0x2a0(%rsp),%rbx
   11e7d:	mov    %rbp,%rax
   11e80:	mul    %rbx
   11e83:	jo     1216f <native_feature_probe::main+0x17df>
   11e89:	mov    %rax,%r12
   11e8c:	add    %rbx,%rax
   11e8f:	jb     1216f <native_feature_probe::main+0x17df>
   11e95:	cmp    0x288(%rsp),%rax
   11e9d:	ja     1216a <native_feature_probe::main+0x17da>
   11ea3:	add    0x280(%rsp),%r12
   11eab:	movzwl 0x2a8(%rsp),%r13d
   11eb4:	lea    0xc0(%rsp),%rdi
   11ebc:	mov    %r12,%rsi
   11ebf:	mov    %rbx,%rdx
   11ec2:	mov    %r13d,%ecx
   11ec5:	call   12760 <native_feature_probe::codec::decode_entry>
   11eca:	movzwl 0xf4(%rsp),%ecx
   11ed2:	movzbl 0xcc(%rsp),%eax
   11eda:	and    $0x8,%al
   11edc:	or     0xfd(%rsp),%al
   11ee3:	or     0xfe(%rsp),%al
   11eea:	movzwl 0xf6(%rsp),%eax
   11ef2:	sete   %dl
   11ef5:	add    $0xfffff830,%ecx
   11efb:	movzwl %cx,%ecx
   11efe:	cmp    $0x7d1,%ecx
   11f04:	setb   %cl
   11f07:	and    %dl,%cl
   11f09:	cmp    $0x1,%cl
   11f0c:	jne    11f22 <native_feature_probe::main+0x1592>
   11f0e:	lea    -0x7d0(%rax),%edx
   11f14:	movzwl %dx,%edx
   11f17:	cmp    $0x7d1,%edx
   11f1d:	setb   %dl
   11f20:	jmp    11f24 <native_feature_probe::main+0x1594>
   11f22:	xor    %edx,%edx
   11f24:	mov    %dl,0x40(%rsp)
   11f28:	movzwl %r13w,%r8d
   11f2c:	xor    %esi,%esi
   11f2e:	cmp    $0x190,%r8d
   11f35:	sete   %sil
   11f39:	lea    0x1c(%rsi),%rdi
   11f3d:	or     $0x1e,%rsi
   11f41:	cmp    %rbx,%rsi
   11f44:	ja     12183 <native_feature_probe::main+0x17f3>
   11f4a:	lea    0x4(%rdi),%r9
   11f4e:	cmp    %rbx,%r9
   11f51:	mov    0x20(%rsp),%r13
   11f56:	ja     1226b <native_feature_probe::main+0x18db>
   11f5c:	xor    %r9d,%r9d
   11f5f:	cmp    $0x190,%r8d
   11f66:	sete   %r9b
   11f6a:	movzwl (%r12,%rdi,1),%edi
   11f6f:	rol    $0x8,%di
   11f73:	movzwl 0x6(%r12,%r9,1),%r8d
   11f79:	test   $0x800,%r8d
   11f80:	jne    11fc8 <native_feature_probe::main+0x1638>
   11f82:	lea    -0x7d0(%rdi),%r9d
   11f89:	movzwl %r9w,%r9d
   11f8d:	cmp    $0x7d1,%r9d
   11f94:	jae    11fc8 <native_feature_probe::main+0x1638>
   11f96:	movzwl (%r12,%rsi,1),%r9d
   11f9b:	rol    $0x8,%r9w
   11fa0:	add    $0xfffff830,%r9d
   11fa7:	movzwl %r9w,%r9d
   11fab:	cmp    $0x7d1,%r9d
   11fb2:	setb   %r9b
   11fb6:	setb   0x2d0(%rsp)
   11fbe:	cmp    %r9b,%dl
   11fc1:	je     11fd8 <native_feature_probe::main+0x1648>
   11fc3:	jmp    12141 <native_feature_probe::main+0x17b1>
   11fc8:	movb   $0x0,0x2d0(%rsp)
   11fd0:	test   %dl,%dl
   11fd2:	jne    12141 <native_feature_probe::main+0x17b1>
   11fd8:	test   %cl,%cl
   11fda:	je     12003 <native_feature_probe::main+0x1673>
   11fdc:	lea    -0x7d0(%rax),%edx
   11fe2:	movzwl %dx,%edx
   11fe5:	cmp    $0x7d1,%edx
   11feb:	setb   %dl
   11fee:	mov    %dl,0x98(%rsp)
   11ff5:	test   $0x800,%r8d
   11ffc:	je     12015 <native_feature_probe::main+0x1685>
   11ffe:	jmp    12093 <native_feature_probe::main+0x1703>
   12003:	xor    %edx,%edx
   12005:	mov    %dl,0x98(%rsp)
   1200c:	test   $0x800,%r8d
   12013:	jne    12093 <native_feature_probe::main+0x1703>
   12015:	mov    %edi,%r8d
   12018:	and    $0xfff,%r8d
   1201f:	movzwl %di,%edi
   12022:	cmp    $0x7000,%edi
   12028:	setae  %r9b
   1202c:	cmp    $0xfa1,%r8d
   12033:	setae  %r10b
   12037:	or     %r9b,%r10b
   1203a:	jne    12093 <native_feature_probe::main+0x1703>
   1203c:	cmp    $0x1000,%edi
   12042:	setb   %dil
   12046:	test   %r8w,%r8w
   1204a:	setne  %r9b
   1204e:	and    %dil,%r9b
   12051:	movzwl %r8w,%edi
   12055:	cmp    $0x7d0,%edi
   1205b:	setae  %dil
   1205f:	and    %r9b,%dil
   12062:	cmp    $0x1,%dil
   12066:	jne    12093 <native_feature_probe::main+0x1703>
   12068:	movzwl (%r12,%rsi,1),%esi
   1206d:	rol    $0x8,%si
   12071:	movzwl %si,%edi
   12074:	and    $0xfff,%esi
   1207a:	cmp    $0x7000,%edi
   12080:	setb   %r8b
   12084:	cmp    $0xfa1,%esi
   1208a:	setb   %r9b
   1208e:	test   %r9b,%r8b
   12091:	jne    120ca <native_feature_probe::main+0x173a>
   12093:	movb   $0x0,0x40(%rsp)
   12098:	test   %dl,%dl
   1209a:	jne    120f8 <native_feature_probe::main+0x1768>
   1209c:	inc    %rbp
   1209f:	add    $0xfffff830,%eax
   120a4:	movzwl %ax,%eax
   120a7:	cmp    $0x7d1,%eax
   120ac:	setb   %al
   120af:	and    %al,%cl
   120b1:	movzbl %cl,%eax
   120b4:	add    %rax,0xb8(%rsp)
   120bc:	cmp    %r15,%rbp
   120bf:	jb     11e6d <native_feature_probe::main+0x14dd>
   120c5:	jmp    117f0 <native_feature_probe::main+0xe60>
   120ca:	cmp    $0x1000,%edi
   120d0:	setb   %dil
   120d4:	test   %si,%si
   120d7:	setne  %r8b
   120db:	and    %dil,%r8b
   120de:	movzwl %si,%esi
   120e1:	cmp    $0x7d0,%esi
   120e7:	setae  %sil
   120eb:	and    %r8b,%sil
   120ee:	mov    %sil,0x40(%rsp)
   120f3:	cmp    %sil,%dl
   120f6:	je     1209c <native_feature_probe::main+0x170c>
   120f8:	lea    0xa0(%rsp),%rax
   12100:	mov    %rax,0x2d0(%rsp)
   12108:	lea    0x2a41(%rip),%rax        # 14b50 <<usize as core::fmt::Display>::fmt>
   1210f:	mov    %rax,0x2d8(%rsp)
   12117:	lea    0x3e3f2(%rip),%rax        # 50510 <__frame_dummy_init_array_entry+0x100>
   1211e:	mov    %rax,0x30(%rsp)
   12123:	lea    -0xad42(%rip),%rax        # 73e8 <GCC_except_table421+0x3024>
   1212a:	mov    %rax,0x10(%rsp)
   1212f:	lea    0x40(%rsp),%r14
   12134:	lea    0x98(%rsp),%rax
   1213c:	mov    %rax,0x28(%rsp)
   12141:	lea    0x2d0(%rsp),%rcx
   12149:	mov    0x28(%rsp),%rdi
   1214e:	mov    %r14,%rsi
   12151:	mov    0x10(%rsp),%rdx
   12156:	mov    0x30(%rsp),%r8
   1215b:	mov    0x8(%rsp),%r12
   12160:	call   108dd <core::panicking::assert_failed::<bool, bool>>
   12165:	jmp    1237f <native_feature_probe::main+0x19ef>
   1216a:	mov    0x20(%rsp),%r13
   1216f:	mov    0x38(%rsp),%rdi
   12174:	mov    0x8(%rsp),%r12
   12179:	call   155e0 <core::option::unwrap_failed>
   1217e:	jmp    1237f <native_feature_probe::main+0x19ef>
   12183:	lea    0x3e426(%rip),%rcx        # 505b0 <__frame_dummy_init_array_entry+0x1a0>
   1218a:	jmp    121e6 <native_feature_probe::main+0x1856>
   1218c:	lea    0x3e44d(%rip),%rcx        # 505e0 <__frame_dummy_init_array_entry+0x1d0>
   12193:	jmp    121e6 <native_feature_probe::main+0x1856>
   12195:	mov    %rsi,%rdi
   12198:	mov    %rdx,%rsi
   1219b:	jmp    121df <native_feature_probe::main+0x184f>
   1219d:	mov    0x188(%rsp),%rax
   121a5:	mov    %rax,0xc0(%rsp)
   121ad:	lea    -0x926d(%rip),%rdi        # 8f47 <core::unicode::unicode_data::grapheme_extend::SHORT_OFFSET_RUNS+0x9fb>
   121b4:	lea    0x3e39d(%rip),%rcx        # 50558 <__frame_dummy_init_array_entry+0x148>
   121bb:	lea    0x3e276(%rip),%r8        # 50438 <__frame_dummy_init_array_entry+0x28>
   121c2:	lea    0xc0(%rsp),%rdx
   121ca:	mov    $0x2b,%esi
   121cf:	call   16780 <core::result::unwrap_failed>
   121d4:	jmp    1237f <native_feature_probe::main+0x19ef>
   121d9:	mov    %rsi,%rdi
   121dc:	mov    %rcx,%rsi
   121df:	lea    0x3e3b2(%rip),%rcx        # 50598 <__frame_dummy_init_array_entry+0x188>
   121e6:	mov    %rbx,%rdx
   121e9:	mov    0x8(%rsp),%r12
   121ee:	mov    0x20(%rsp),%r13
   121f3:	call   15510 <core::slice::index::slice_index_fail>
   121f8:	jmp    1237f <native_feature_probe::main+0x19ef>
   121fd:	lea    0x180(%rsp),%rdi
   12205:	mov    $0x1,%ecx
   1220a:	mov    $0x1,%r8d
   12210:	xor    %esi,%esi
   12212:	mov    %rbp,%rdx
   12215:	call   21f70 <<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>>
   1221a:	mov    0x188(%rsp),%rdi
   12222:	mov    0x190(%rsp),%rbx
   1222a:	jmp    10e85 <native_feature_probe::main+0x4f5>
   1222f:	mov    0x188(%rsp),%rax
   12237:	mov    %rax,0xc0(%rsp)
   1223f:	lea    -0x92ff(%rip),%rdi        # 8f47 <core::unicode::unicode_data::grapheme_extend::SHORT_OFFSET_RUNS+0x9fb>
   12246:	lea    0x3e30b(%rip),%rcx        # 50558 <__frame_dummy_init_array_entry+0x148>
   1224d:	lea    0x3e214(%rip),%r8        # 50468 <__frame_dummy_init_array_entry+0x58>
   12254:	lea    0xc0(%rsp),%rdx
   1225c:	mov    $0x2b,%esi
   12261:	call   16780 <core::result::unwrap_failed>
   12266:	jmp    1237f <native_feature_probe::main+0x19ef>
   1226b:	mov    %rsi,%rdi
   1226e:	mov    %r9,%rsi
   12271:	jmp    121df <native_feature_probe::main+0x184f>
   12276:	lea    0x3f66b(%rip),%rcx        # 518e8 <__frame_dummy_init_array_entry+0x14d8>
   1227d:	xor    %edi,%edi
   1227f:	mov    %rbp,%rdx
   12282:	call   15510 <core::slice::index::slice_index_fail>
   12287:	jmp    1237f <native_feature_probe::main+0x19ef>
   1228c:	lea    -0xabf2(%rip),%rdi        # 76a1 <GCC_except_table421+0x32dd>
   12293:	lea    0x3e28e(%rip),%rdx        # 50528 <__frame_dummy_init_array_entry+0x118>
   1229a:	mov    $0xb,%esi
   1229f:	call   16740 <core::option::expect_failed>
   122a4:	jmp    1237f <native_feature_probe::main+0x19ef>
   122a9:	mov    $0x1,%edi
   122ae:	mov    %r15,%rsi
   122b1:	call   13524 <alloc::raw_vec::handle_error>
   122b6:	jmp    1237f <native_feature_probe::main+0x19ef>
   122bb:	xor    %esi,%esi
   122bd:	jmp    122fc <native_feature_probe::main+0x196c>
   122bf:	mov    $0x1,%sil
   122c2:	jmp    122fc <native_feature_probe::main+0x196c>
   122c4:	lea    0x3e2fd(%rip),%rdx        # 505c8 <__frame_dummy_init_array_entry+0x1b8>
   122cb:	mov    $0x6,%edi
   122d0:	mov    %rbx,%rsi
   122d3:	mov    0x8(%rsp),%r12
   122d8:	mov    0x20(%rsp),%r13
   122dd:	call   14b13 <core::panicking::panic_bounds_check>
   122e2:	jmp    1237f <native_feature_probe::main+0x19ef>
   122e7:	mov    0x18(%rsp),%r14
   122ec:	mov    0x8(%rsp),%r12
   122f1:	mov    $0xa,%bpl
   122f4:	jmp    116cc <native_feature_probe::main+0xd3c>
   122f9:	mov    $0x2,%sil
   122fc:	mov    %sil,0x180(%rsp)
   12304:	lea    -0x93c4(%rip),%rdi        # 8f47 <core::unicode::unicode_data::grapheme_extend::SHORT_OFFSET_RUNS+0x9fb>
   1230b:	lea    0x3e266(%rip),%rcx        # 50578 <__frame_dummy_init_array_entry+0x168>
   12312:	lea    0x3e137(%rip),%r8        # 50450 <__frame_dummy_init_array_entry+0x40>
   12319:	lea    0x180(%rsp),%rdx
   12321:	mov    $0x2b,%esi
   12326:	call   16780 <core::result::unwrap_failed>
   1232b:	jmp    1237f <native_feature_probe::main+0x19ef>
   1232d:	xor    %ebp,%ebp
   1232f:	mov    0x18(%rsp),%r14
   12334:	jmp    116d9 <native_feature_probe::main+0xd49>
   12339:	mov    $0x1,%bpl
   1233c:	mov    0x18(%rsp),%r14
   12341:	jmp    116d9 <native_feature_probe::main+0xd49>
   12346:	mov    $0x8,%edi
   1234b:	mov    %r15,%rsi
   1234e:	call   13524 <alloc::raw_vec::handle_error>
   12353:	mov    $0x4,%bpl
   12356:	jmp    116c7 <native_feature_probe::main+0xd37>
   1235b:	mov    %r10,0x68(%rsp)
   12360:	lea    0x3e291(%rip),%rdx        # 505f8 <__frame_dummy_init_array_entry+0x1e8>
   12367:	mov    0x68(%rsp),%rsi
   1236c:	call   14b13 <core::panicking::panic_bounds_check>
   12371:	jmp    1237f <native_feature_probe::main+0x19ef>
   12373:	lea    0x3e11e(%rip),%rdi        # 50498 <__frame_dummy_init_array_entry+0x88>
   1237a:	call   16960 <core::panicking::panic_const::panic_const_div_by_zero>
   1237f:	ud2
   12381:	mov    0x8(%rsp),%r12
   12386:	mov    $0xa,%bpl
   12389:	jmp    116c7 <native_feature_probe::main+0xd37>
   1238e:	mov    0x18(%rsp),%r14
   12393:	jmp    116d9 <native_feature_probe::main+0xd49>
   12398:	jmp    1239a <native_feature_probe::main+0x1a0a>
   1239a:	mov    %rax,%rbx
   1239d:	lea    0xc0(%rsp),%rdi
   123a5:	call   10730 <core::ptr::drop_glue::<native_feature_probe::codec::Names>>
   123aa:	mov    0x18(%rsp),%r14
   123af:	mov    0x8(%rsp),%r12
   123b4:	jmp    124ba <native_feature_probe::main+0x1b2a>
   123b9:	jmp    124a0 <native_feature_probe::main+0x1b10>
   123be:	jmp    12446 <native_feature_probe::main+0x1ab6>
   123c3:	mov    %rax,%rbx
   123c6:	test   %r14,%r14
   123c9:	je     123ec <native_feature_probe::main+0x1a5c>
   123cb:	mov    %r15,%rdi
   123ce:	jmp    123e6 <native_feature_probe::main+0x1a56>
   123d0:	mov    %rax,%rbx
   123d3:	cmpq   $0x0,0x180(%rsp)
   123dc:	je     123ec <native_feature_probe::main+0x1a5c>
   123de:	mov    0x188(%rsp),%rdi
   123e6:	call   *0x3fdcc(%rip)        # 521b8 <free@GLIBC_2.2.5>
   123ec:	mov    0x18(%rsp),%r14
   123f1:	mov    0x8(%rsp),%r12
   123f6:	mov    0x20(%rsp),%r13
   123fb:	jmp    124d7 <native_feature_probe::main+0x1b47>
   12400:	mov    %rax,%rbx
   12403:	jmp    124e5 <native_feature_probe::main+0x1b55>
   12408:	mov    %rax,%rbx
   1240b:	test   %r15,%r15
   1240e:	je     12431 <native_feature_probe::main+0x1aa1>
   12410:	mov    %r12,%rdi
   12413:	call   *0x3fd9f(%rip)        # 521b8 <free@GLIBC_2.2.5>
   12419:	lea    0x180(%rsp),%rdi
   12421:	call   4e350 <core::ptr::drop_glue::<alloc::vec::Vec<std::ffi::os_str::OsString>>>
   12426:	mov    %rbx,%rdi
   12429:	call   4f3f0 <_Unwind_Resume@plt>
   1242e:	mov    %rax,%rbx
   12431:	lea    0x180(%rsp),%rdi
   12439:	call   4e350 <core::ptr::drop_glue::<alloc::vec::Vec<std::ffi::os_str::OsString>>>
   1243e:	mov    %rbx,%rdi
   12441:	call   4f3f0 <_Unwind_Resume@plt>
   12446:	mov    %rax,%rbx
   12449:	mov    0x8(%rsp),%r12
   1244e:	mov    0x20(%rsp),%r13
   12453:	jmp    124a3 <native_feature_probe::main+0x1b13>
   12455:	mov    %rax,%rbx
   12458:	lea    0x180(%rsp),%rdi
   12460:	call   107d0 <core::ptr::drop_glue::<std::env::ArgsOs>>
   12465:	mov    %rbx,%rdi
   12468:	call   4f3f0 <_Unwind_Resume@plt>
   1246d:	mov    %rax,%rbx
   12470:	lea    0xc0(%rsp),%rdi
   12478:	call   10850 <core::ptr::drop_glue::<std::io::error::Error>>
   1247d:	mov    0x18(%rsp),%r14
   12482:	jmp    124d7 <native_feature_probe::main+0x1b47>
   12484:	call   16843 <core::panicking::panic_in_cleanup>
   12489:	mov    %rax,%rbx
   1248c:	lea    0xc0(%rsp),%rdi
   12494:	call   10850 <core::ptr::drop_glue::<std::io::error::Error>>
   12499:	jmp    124e5 <native_feature_probe::main+0x1b55>
   1249b:	call   16843 <core::panicking::panic_in_cleanup>
   124a0:	mov    %rax,%rbx
   124a3:	lea    0x180(%rsp),%rdi
   124ab:	call   10730 <core::ptr::drop_glue::<native_feature_probe::codec::Names>>
   124b0:	mov    0x18(%rsp),%r14
   124b5:	jmp    124d7 <native_feature_probe::main+0x1b47>
   124b7:	mov    %rax,%rbx
   124ba:	mov    0x20(%rsp),%r13
   124bf:	cmpq   $0x0,0x50(%rsp)
   124c5:	je     124d7 <native_feature_probe::main+0x1b47>
   124c7:	mov    0x28(%rsp),%rdi
   124cc:	call   *0x3fce6(%rip)        # 521b8 <free@GLIBC_2.2.5>
   124d2:	jmp    124d7 <native_feature_probe::main+0x1b47>
   124d4:	mov    %rax,%rbx
   124d7:	test   %r13,%r13
   124da:	je     124e5 <native_feature_probe::main+0x1b55>
   124dc:	mov    %r12,%rdi
   124df:	call   *0x3fcd3(%rip)        # 521b8 <free@GLIBC_2.2.5>
   124e5:	cmpq   $0x0,0xb0(%rsp)
   124ee:	jne    124f8 <native_feature_probe::main+0x1b68>
   124f0:	mov    %rbx,%rdi
   124f3:	call   4f3f0 <_Unwind_Resume@plt>
   124f8:	mov    %r14,%rdi
   124fb:	call   *0x3fcb7(%rip)        # 521b8 <free@GLIBC_2.2.5>
   12501:	mov    %rbx,%rdi
   12504:	call   4f3f0 <_Unwind_Resume@plt>
