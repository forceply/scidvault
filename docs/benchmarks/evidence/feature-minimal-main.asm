
qualification/metadata/target/probe-bins/minimal:     file format elf64-x86-64


Disassembly of section .text:

0000000000010a80 <native_feature_probe::main>:
   10a80:	push   %rbp
   10a81:	push   %r15
   10a83:	push   %r14
   10a85:	push   %r13
   10a87:	push   %r12
   10a89:	push   %rbx
   10a8a:	sub    $0x388,%rsp
   10a91:	mov    0x43310(%rip),%rax        # 53da8 <std::sys::args::unix::imp::ARGV>
   10a98:	mov    %rax,0x18(%rsp)
   10a9d:	test   %rax,%rax
   10aa0:	je     10bf9 <native_feature_probe::main+0x179>
   10aa6:	movabs $0x555555555555555,%rax
   10ab0:	mov    0x432e9(%rip),%r12        # 53da0 <std::sys::args::unix::imp::ARGC>
   10ab7:	cmp    %rax,%r12
   10aba:	jbe    10ac1 <native_feature_probe::main+0x41>
   10abc:	call   13660 <alloc::raw_vec::capacity_overflow>
   10ac1:	test   %r12,%r12
   10ac4:	je     10bf9 <native_feature_probe::main+0x179>
   10aca:	lea    0x0(,%r12,8),%rax
   10ad2:	lock incq 0x4327e(%rip)        # 53d58 <native_feature_probe::ALLOCS>
   10ada:	lea    (%rax,%rax,2),%r15
   10ade:	lock add %r15,0x4326a(%rip)        # 53d50 <native_feature_probe::BYTES>
   10ae6:	mov    %r15,%rdi
   10ae9:	call   *0x416d9(%rip)        # 521c8 <malloc@GLIBC_2.2.5>
   10aef:	test   %rax,%rax
   10af2:	je     12436 <native_feature_probe::main+0x19b6>
   10af8:	mov    %rax,%rbx
   10afb:	mov    %r12,0x180(%rsp)
   10b03:	mov    %rax,0x188(%rsp)
   10b0b:	movq   $0x0,0x190(%rsp)
   10b17:	mov    $0x2,%r14d
   10b1d:	xor    %ebp,%ebp
   10b1f:	mov    %r12,0x10(%rsp)
   10b24:	jmp    10b70 <native_feature_probe::main+0xf0>
   10b26:	cs nopw 0x0(%rax,%rax,1)
   10b30:	lea    0x180(%rsp),%rdi
   10b38:	call   3fcd0 <<alloc::raw_vec::RawVec<gimli::read::unit::AttributeValue<gimli::read::endian_slice::EndianSlice<gimli::endianity::LittleEndian>, usize>>>::grow_one>
   10b3d:	mov    0x188(%rsp),%rbx
   10b45:	inc    %rbp
   10b48:	mov    %r15,-0x10(%rbx,%r14,8)
   10b4d:	mov    %r12,-0x8(%rbx,%r14,8)
   10b52:	mov    %r15,(%rbx,%r14,8)
   10b56:	mov    %rbp,0x190(%rsp)
   10b5e:	add    $0x3,%r14
   10b62:	mov    0x10(%rsp),%r12
   10b67:	cmp    %rbp,%r12
   10b6a:	je     117fd <native_feature_probe::main+0xd7d>
   10b70:	mov    0x18(%rsp),%rax
   10b75:	mov    (%rax,%rbp,8),%r13
   10b79:	test   %r13,%r13
   10b7c:	je     11800 <native_feature_probe::main+0xd80>
   10b82:	mov    %r13,%rdi
   10b85:	call   *0x41655(%rip)        # 521e0 <strlen@GLIBC_2.2.5>
   10b8b:	mov    %rax,%r15
   10b8e:	test   %rax,%rax
   10b91:	je     10be0 <native_feature_probe::main+0x160>
   10b93:	lock incq 0x431bd(%rip)        # 53d58 <native_feature_probe::ALLOCS>
   10b9b:	lock add %r15,0x431ad(%rip)        # 53d50 <native_feature_probe::BYTES>
   10ba3:	mov    %r15,%rdi
   10ba6:	call   *0x4161c(%rip)        # 521c8 <malloc@GLIBC_2.2.5>
   10bac:	test   %rax,%rax
   10baf:	je     12399 <native_feature_probe::main+0x1919>
   10bb5:	mov    %rax,%r12
   10bb8:	mov    %rax,%rdi
   10bbb:	mov    %r13,%rsi
   10bbe:	mov    %r15,%rdx
   10bc1:	call   *0x41611(%rip)        # 521d8 <memcpy@GLIBC_2.14>
   10bc7:	cmp    0x180(%rsp),%rbp
   10bcf:	jne    10b45 <native_feature_probe::main+0xc5>
   10bd5:	jmp    10b30 <native_feature_probe::main+0xb0>
   10bda:	nopw   0x0(%rax,%rax,1)
   10be0:	mov    $0x1,%r12d
   10be6:	cmp    0x180(%rsp),%rbp
   10bee:	jne    10b45 <native_feature_probe::main+0xc5>
   10bf4:	jmp    10b30 <native_feature_probe::main+0xb0>
   10bf9:	mov    $0x8,%ebx
   10bfe:	xor    %ebp,%ebp
   10c00:	xor    %ecx,%ecx
   10c02:	lea    0x0(,%rbp,8),%rax
   10c0a:	lea    (%rax,%rax,2),%r12
   10c0e:	lea    (%rbx,%r12,1),%rax
   10c12:	test   %rbp,%rbp
   10c15:	mov    $0x18,%r15d
   10c1b:	cmove  %rbp,%r15
   10c1f:	lea    (%rbx,%r15,1),%rdx
   10c23:	xor    %r14d,%r14d
   10c26:	mov    %rbx,0x180(%rsp)
   10c2e:	mov    %rcx,0x10(%rsp)
   10c33:	mov    %rcx,0x190(%rsp)
   10c3b:	mov    %rax,0x198(%rsp)
   10c43:	mov    %rdx,0x188(%rsp)
   10c4b:	test   %rbp,%rbp
   10c4e:	setne  %al
   10c51:	je     1237c <native_feature_probe::main+0x18fc>
   10c57:	mov    %al,%r14b
   10c5a:	lea    0x8(%rbx),%rbp
   10c5e:	mov    0x41553(%rip),%r13        # 521b8 <free@GLIBC_2.2.5>
   10c65:	jmp    10c79 <native_feature_probe::main+0x1f9>
   10c67:	nopw   0x0(%rax,%rax,1)
   10c70:	add    $0x18,%rbp
   10c74:	dec    %r14
   10c77:	je     10c89 <native_feature_probe::main+0x209>
   10c79:	cmpq   $0x0,-0x8(%rbp)
   10c7e:	je     10c70 <native_feature_probe::main+0x1f0>
   10c80:	mov    0x0(%rbp),%rdi
   10c84:	call   *%r13
   10c87:	jmp    10c70 <native_feature_probe::main+0x1f0>
   10c89:	cmp    %r12,%r15
   10c8c:	je     1237c <native_feature_probe::main+0x18fc>
   10c92:	lea    (%rbx,%r15,1),%rcx
   10c96:	lea    0x18(%rcx),%rax
   10c9a:	mov    %rax,0x188(%rsp)
   10ca2:	mov    (%rcx),%rax
   10ca5:	mov    %rax,0xb0(%rsp)
   10cad:	cmp    $0xffffffffffffffff,%rax
   10cb1:	je     1237c <native_feature_probe::main+0x18fc>
   10cb7:	lea    (%rbx,%r15,1),%rcx
   10cbb:	mov    0x8(%rcx),%rax
   10cbf:	mov    %rax,0x18(%rsp)
   10cc4:	mov    0x10(%rcx),%rbp
   10cc8:	lea    0x18(%r15),%rcx
   10ccc:	mov    %r12,%rax
   10ccf:	sub    %rcx,%rax
   10cd2:	movabs $0xaaaaaaaaaaaaaaab,%rdx
   10cdc:	mul    %rdx
   10cdf:	cmp    %rcx,%r12
   10ce2:	jne    10d7c <native_feature_probe::main+0x2fc>
   10ce8:	cmpq   $0x0,0x10(%rsp)
   10cee:	je     10cf9 <native_feature_probe::main+0x279>
   10cf0:	mov    %rbx,%rdi
   10cf3:	call   *0x414bf(%rip)        # 521b8 <free@GLIBC_2.2.5>
   10cf9:	lea    0x180(%rsp),%rdi
   10d01:	mov    0x18(%rsp),%r14
   10d06:	mov    %r14,%rsi
   10d09:	mov    %rbp,%rdx
   10d0c:	call   4ede0 <std::fs::read::inner>
   10d11:	mov    0x180(%rsp),%r13
   10d19:	cmp    $0xffffffffffffffff,%r13
   10d1d:	je     1228d <native_feature_probe::main+0x180d>
   10d23:	mov    0x188(%rsp),%r12
   10d2b:	mov    0x190(%rsp),%rcx
   10d33:	cmp    $0x11,%rcx
   10d37:	jb     123ab <native_feature_probe::main+0x192b>
   10d3d:	movabs $0x69732e64696353,%rax
   10d47:	cmp    %rax,(%r12)
   10d4b:	jne    123af <native_feature_probe::main+0x192f>
   10d51:	movzwl 0x8(%r12),%edx
   10d57:	mov    %edx,%eax
   10d59:	rol    $0x8,%ax
   10d5d:	lea    -0x12c(%rax),%esi
   10d63:	cmp    $0x64,%si
   10d67:	jae    10dac <native_feature_probe::main+0x32c>
   10d69:	movaps -0xc7d0(%rip),%xmm0        # 45a0 <GCC_except_table421+0x1dc>
   10d70:	mov    $0x2e,%edi
   10d75:	mov    $0x80,%edx
   10d7a:	jmp    10dcc <native_feature_probe::main+0x34c>
   10d7c:	mov    %rdx,%r14
   10d7f:	shr    $0x4,%r14
   10d83:	add    %rbx,%r15
   10d86:	add    $0x20,%r15
   10d8a:	jmp    10d9d <native_feature_probe::main+0x31d>
   10d8c:	nopl   0x0(%rax)
   10d90:	add    $0x18,%r15
   10d94:	dec    %r14
   10d97:	je     10ce8 <native_feature_probe::main+0x268>
   10d9d:	cmpq   $0x0,-0x8(%r15)
   10da2:	je     10d90 <native_feature_probe::main+0x310>
   10da4:	mov    (%r15),%rdi
   10da7:	call   *%r13
   10daa:	jmp    10d90 <native_feature_probe::main+0x310>
   10dac:	movzwl %dx,%edx
   10daf:	cmp    $0x9001,%edx
   10db5:	jne    123e9 <native_feature_probe::main+0x1969>
   10dbb:	movaps -0xc942(%rip),%xmm0        # 4480 <GCC_except_table421+0xbc>
   10dc2:	mov    $0x2f,%edi
   10dc7:	mov    $0xb6,%edx
   10dcc:	xor    %esi,%esi
   10dce:	cmp    %rcx,%rdx
   10dd1:	ja     123ec <native_feature_probe::main+0x196c>
   10dd7:	movzbl 0xe(%r12),%r8d
   10ddd:	shl    $0x10,%r8d
   10de1:	movzbl 0xf(%r12),%r9d
   10de7:	shl    $0x8,%r9d
   10deb:	or     %r8d,%r9d
   10dee:	movzbl 0x10(%r12),%r8d
   10df4:	or     %r9,%r8
   10df7:	imul   %rdi,%r8
   10dfb:	lea    (%r8,%rdx,1),%rdi
   10dff:	cmp    %rcx,%rdi
   10e02:	ja     123ec <native_feature_probe::main+0x196c>
   10e08:	add    %r12,%rdx
   10e0b:	mov    %rdx,0x280(%rsp)
   10e13:	mov    %r8,0x288(%rsp)
   10e1b:	mov    %r12,0x290(%rsp)
   10e23:	movups %xmm0,0x298(%rsp)
   10e2b:	mov    %ax,0x2a8(%rsp)
   10e33:	test   %rbp,%rbp
   10e36:	je     10e41 <native_feature_probe::main+0x3c1>
   10e38:	cmpb   $0x2f,(%r14)
   10e3c:	sete   %al
   10e3f:	jmp    10e43 <native_feature_probe::main+0x3c3>
   10e41:	xor    %eax,%eax
   10e43:	mov    %r14,0x180(%rsp)
   10e4b:	mov    %rbp,0x188(%rsp)
   10e53:	movb   $0xff,0x190(%rsp)
   10e5b:	mov    %al,0x1ba(%rsp)
   10e62:	movw   $0x201,0x1b8(%rsp)
   10e6c:	lea    0xc0(%rsp),%rdi
   10e74:	lea    0x180(%rsp),%rsi
   10e7c:	call   29b10 <<std::path::Components as core::iter::traits::double_ended::DoubleEndedIterator>::next_back>
   10e81:	movzbl 0xc0(%rsp),%eax
   10e89:	cmp    $0xff,%al
   10e8b:	je     10f27 <native_feature_probe::main+0x4a7>
   10e91:	cmp    $0x9,%al
   10e93:	jne    10f27 <native_feature_probe::main+0x4a7>
   10e99:	mov    0xc8(%rsp),%rcx
   10ea1:	mov    0xd0(%rsp),%rax
   10ea9:	cmp    $0x2,%rax
   10ead:	jne    10eb6 <native_feature_probe::main+0x436>
   10eaf:	cmpw   $0x2e2e,(%rcx)
   10eb4:	je     10f27 <native_feature_probe::main+0x4a7>
   10eb6:	mov    %rax,%rsi
   10eb9:	nopl   0x0(%rax)
   10ec0:	test   %rsi,%rsi
   10ec3:	je     10f27 <native_feature_probe::main+0x4a7>
   10ec5:	mov    %rsi,%rdx
   10ec8:	dec    %rsi
   10ecb:	cmpb   $0x2e,-0x1(%rcx,%rdx,1)
   10ed0:	jne    10ec0 <native_feature_probe::main+0x440>
   10ed2:	test   %rsi,%rsi
   10ed5:	je     10f27 <native_feature_probe::main+0x4a7>
   10ed7:	sub    %rdx,%rax
   10eda:	mov    %rbp,%rsi
   10edd:	sub    %rax,%rsi
   10ee0:	jb     12366 <native_feature_probe::main+0x18e6>
   10ee6:	lea    0x3(%rsi),%rbx
   10eea:	mov    %rsi,%rbp
   10eed:	test   %rbx,%rbx
   10ef0:	js     10f30 <native_feature_probe::main+0x4b0>
   10ef2:	je     10f3a <native_feature_probe::main+0x4ba>
   10ef4:	lock incq 0x42e5c(%rip)        # 53d58 <native_feature_probe::ALLOCS>
   10efc:	lock add %rbx,0x42e4c(%rip)        # 53d50 <native_feature_probe::BYTES>
   10f04:	mov    %rbx,%rdi
   10f07:	call   *0x412bb(%rip)        # 521c8 <malloc@GLIBC_2.2.5>
   10f0d:	mov    %rax,%rdi
   10f10:	test   %rax,%rax
   10f13:	jne    10f3f <native_feature_probe::main+0x4bf>
   10f15:	mov    $0x1,%edi
   10f1a:	mov    %rbx,%rsi
   10f1d:	call   13524 <alloc::raw_vec::handle_error>
   10f22:	jmp    1246f <native_feature_probe::main+0x19ef>
   10f27:	lea    0x4(%rbp),%rbx
   10f2b:	test   %rbx,%rbx
   10f2e:	jns    10ef2 <native_feature_probe::main+0x472>
   10f30:	call   13660 <alloc::raw_vec::capacity_overflow>
   10f35:	jmp    1246f <native_feature_probe::main+0x19ef>
   10f3a:	mov    $0x1,%edi
   10f3f:	mov    %rbx,0x180(%rsp)
   10f47:	mov    %rdi,0x188(%rsp)
   10f4f:	movq   $0x0,0x190(%rsp)
   10f5b:	cmp    %rbx,%rbp
   10f5e:	mov    %r12,0x8(%rsp)
   10f63:	mov    %r13,0x20(%rsp)
   10f68:	ja     122ed <native_feature_probe::main+0x186d>
   10f6e:	xor    %ebx,%ebx
   10f70:	test   %rbp,%rbp
   10f73:	je     10f84 <native_feature_probe::main+0x504>
   10f75:	add    %rbx,%rdi
   10f78:	mov    %r14,%rsi
   10f7b:	mov    %rbp,%rdx
   10f7e:	call   *0x41254(%rip)        # 521d8 <memcpy@GLIBC_2.14>
   10f84:	add    %rbp,%rbx
   10f87:	mov    %rbx,0x190(%rsp)
   10f8f:	lea    -0x991d(%rip),%rsi        # 7679 <GCC_except_table421+0x32b5>
   10f96:	lea    0x180(%rsp),%rdi
   10f9e:	mov    $0x3,%edx
   10fa3:	call   45120 <<std::path::PathBuf>::_set_extension>
   10fa8:	mov    0x180(%rsp),%r14
   10fb0:	mov    0x188(%rsp),%r15
   10fb8:	mov    0x190(%rsp),%rdx
   10fc0:	lea    0x180(%rsp),%rdi
   10fc8:	mov    %r15,%rsi
   10fcb:	call   4ede0 <std::fs::read::inner>
   10fd0:	test   %r14,%r14
   10fd3:	je     10fde <native_feature_probe::main+0x55e>
   10fd5:	mov    %r15,%rdi
   10fd8:	call   *0x411da(%rip)        # 521b8 <free@GLIBC_2.2.5>
   10fde:	mov    0x180(%rsp),%rcx
   10fe6:	cmp    $0xffffffffffffffff,%rcx
   10fea:	je     1231f <native_feature_probe::main+0x189f>
   10ff0:	mov    0x188(%rsp),%rdx
   10ff8:	mov    0x190(%rsp),%rsi
   11000:	cmp    $0x24,%rsi
   11004:	mov    %rdx,0x28(%rsp)
   11009:	mov    %rcx,0x50(%rsp)
   1100e:	jb     1241d <native_feature_probe::main+0x199d>
   11014:	movabs $0x6e732e64696353,%rax
   1101e:	cmp    %rax,(%rdx)
   11021:	jne    12429 <native_feature_probe::main+0x19a9>
   11027:	xorps  %xmm0,%xmm0
   1102a:	movups %xmm0,0xd0(%rsp)
   11032:	movups %xmm0,0x100(%rsp)
   1103a:	movups %xmm0,0x130(%rsp)
   11042:	movups %xmm0,0x160(%rsp)
   1104a:	movups %xmm0,0xe8(%rsp)
   11052:	movups %xmm0,0x118(%rsp)
   1105a:	movups %xmm0,0x148(%rsp)
   11062:	movq   $0x0,0xc0(%rsp)
   1106e:	movq   $0x1,0xc8(%rsp)
   1107a:	movq   $0x4,0xe0(%rsp)
   11086:	movq   $0x1,0xf8(%rsp)
   11092:	movq   $0x4,0x110(%rsp)
   1109e:	movq   $0x1,0x128(%rsp)
   110aa:	movq   $0x4,0x140(%rsp)
   110b6:	movq   $0x1,0x158(%rsp)
   110c2:	movq   $0x4,0x170(%rsp)
   110ce:	movq   $0x0,0x178(%rsp)
   110da:	mov    $0x24,%ebx
   110df:	xor    %edi,%edi
   110e1:	mov    $0x3,%r8d
   110e7:	xor    %r9d,%r9d
   110ea:	mov    %rsi,0x30(%rsp)
   110ef:	lea    (%r9,%r9,2),%rax
   110f3:	movzbl 0xc(%rdx,%rax,1),%r10d
   110f9:	movzbl 0xd(%rdx,%rax,1),%r15d
   110ff:	movzbl 0xe(%rdx,%rax,1),%ebp
   11104:	movzbl 0x18(%rdx,%rax,1),%ecx
   11109:	cmp    $0x1,%r10d
   1110d:	mov    $0x3,%r11d
   11113:	sbb    $0x0,%r11
   11117:	xor    %r13d,%r13d
   1111a:	movzbl 0x19(%rdx,%rax,1),%eax
   1111f:	or     %cl,%al
   11121:	setne  %r13b
   11125:	inc    %r13
   11128:	test   %cl,%cl
   1112a:	cmovne %r8,%r13
   1112e:	lea    (%r11,%r13,1),%rcx
   11132:	inc    %rcx
   11135:	mov    %rsi,%rax
   11138:	sub    %rbx,%rax
   1113b:	mov    %rax,%rdx
   1113e:	shr    $0x20,%rdx
   11142:	je     1114b <native_feature_probe::main+0x6cb>
   11144:	xor    %edx,%edx
   11146:	div    %rcx
   11149:	jmp    1114f <native_feature_probe::main+0x6cf>
   1114b:	xor    %edx,%edx
   1114d:	div    %ecx
   1114f:	mov    %rbx,0x10(%rsp)
   11154:	mov    %r10d,%r14d
   11157:	shl    $0x10,%r14d
   1115b:	shl    $0x8,%r15d
   1115f:	mov    %rbp,0x78(%rsp)
   11164:	add    %r14d,%ebp
   11167:	or     %r15d,%ebp
   1116a:	cmp    %rbp,%rax
   1116d:	jb     117b5 <native_feature_probe::main+0xd35>
   11173:	mov    %r11,0x60(%rsp)
   11178:	lea    (%rsp,%rdi,1),%r11
   1117c:	add    $0xc0,%r11
   11183:	mov    0x18(%r11),%rsi
   11187:	mov    0x28(%r11),%rbx
   1118b:	mov    %rsi,%rax
   1118e:	sub    %rbx,%rax
   11191:	cmp    %rbp,%rax
   11194:	mov    %rdi,0x88(%rsp)
   1119c:	mov    %r9,0x80(%rsp)
   111a4:	mov    %r10d,0x58(%rsp)
   111a9:	mov    %r13,0x38(%rsp)
   111ae:	jb     114b1 <native_feature_probe::main+0xa31>
   111b4:	mov    %rsi,%r12
   111b7:	mov    %rbp,%r13
   111ba:	mov    %rbp,%r10
   111bd:	sub    %rbx,%r13
   111c0:	jbe    1127e <native_feature_probe::main+0x7fe>
   111c6:	sub    %rbx,%r12
   111c9:	mov    %rbx,%r10
   111cc:	cmp    %r12,%r13
   111cf:	ja     11796 <native_feature_probe::main+0xd16>
   111d5:	lea    (%r10,%r10,2),%rax
   111d9:	shl    $0x2,%rax
   111dd:	add    0x20(%r11),%rax
   111e1:	cmp    $0x2,%r13d
   111e5:	jb     11275 <native_feature_probe::main+0x7f5>
   111eb:	not    %rbx
   111ee:	add    %rbp,%rbx
   111f1:	lea    -0x2(%r13),%rdx
   111f5:	mov    %ebx,%ecx
   111f7:	and    $0x7,%ecx
   111fa:	cmp    $0x7,%rdx
   111fe:	jb     11260 <native_feature_probe::main+0x7e0>
   11200:	and    $0xfffffffffffffff8,%rbx
   11204:	data16 data16 cs nopw 0x0(%rax,%rax,1)
   11210:	movl   $0x0,(%rax)
   11216:	movl   $0x0,0xc(%rax)
   1121d:	movl   $0x0,0x18(%rax)
   11224:	movl   $0x0,0x24(%rax)
   1122b:	movl   $0x0,0x30(%rax)
   11232:	movl   $0x0,0x3c(%rax)
   11239:	movl   $0x0,0x48(%rax)
   11240:	movl   $0x0,0x54(%rax)
   11247:	add    $0x60,%rax
   1124b:	add    $0xfffffffffffffff8,%rbx
   1124f:	jne    11210 <native_feature_probe::main+0x790>
   11251:	test   %rcx,%rcx
   11254:	je     1126f <native_feature_probe::main+0x7ef>
   11256:	cs nopw 0x0(%rax,%rax,1)
   11260:	movl   $0x0,(%rax)
   11266:	add    $0xc,%rax
   1126a:	dec    %rcx
   1126d:	jne    11260 <native_feature_probe::main+0x7e0>
   1126f:	add    %r13,%r10
   11272:	dec    %r10
   11275:	movl   $0x0,(%rax)
   1127b:	inc    %r10
   1127e:	mov    %r10,0x28(%r11)
   11282:	xorps  %xmm0,%xmm0
   11285:	movups %xmm0,0x26f(%rsp)
   1128d:	movaps %xmm0,0x260(%rsp)
   11295:	movaps %xmm0,0x250(%rsp)
   1129d:	movaps %xmm0,0x240(%rsp)
   112a5:	movaps %xmm0,0x230(%rsp)
   112ad:	movaps %xmm0,0x220(%rsp)
   112b5:	movaps %xmm0,0x210(%rsp)
   112bd:	movaps %xmm0,0x200(%rsp)
   112c5:	movaps %xmm0,0x1f0(%rsp)
   112cd:	movaps %xmm0,0x1e0(%rsp)
   112d5:	movaps %xmm0,0x1d0(%rsp)
   112dd:	movaps %xmm0,0x1c0(%rsp)
   112e5:	movaps %xmm0,0x1b0(%rsp)
   112ed:	movaps %xmm0,0x1a0(%rsp)
   112f5:	movaps %xmm0,0x190(%rsp)
   112fd:	movaps %xmm0,0x180(%rsp)
   11305:	test   %rbp,%rbp
   11308:	je     1146e <native_feature_probe::main+0x9ee>
   1130e:	mov    0x10(%rsp),%rsi
   11313:	mov    %rsi,%rax
   11316:	add    0x60(%rsp),%rax
   1131b:	setb   %cl
   1131e:	mov    0x30(%rsp),%r9
   11323:	cmp    %r9,%rax
   11326:	seta   %dl
   11329:	or     %cl,%dl
   1132b:	mov    0x8(%rsp),%r12
   11330:	jne    117b5 <native_feature_probe::main+0xd35>
   11336:	mov    0x28(%rsp),%r8
   1133b:	movzwl (%r8,%rsi,1),%ecx
   11340:	rol    $0x8,%cx
   11344:	movzwl %cx,%ecx
   11347:	mov    0x58(%rsp),%edx
   1134b:	test   %dl,%dl
   1134d:	je     1135a <native_feature_probe::main+0x8da>
   1134f:	movzbl 0x2(%r8,%rsi,1),%edx
   11355:	shl    $0x8,%ecx
   11358:	or     %edx,%ecx
   1135a:	mov    0x38(%rsp),%rdx
   1135f:	add    %rdx,%rax
   11362:	cmp    %r9,%rax
   11365:	jae    117b5 <native_feature_probe::main+0xd35>
   1136b:	mov    %ecx,%edi
   1136d:	cmp    %ebp,%edi
   1136f:	jae    12443 <native_feature_probe::main+0x19c3>
   11375:	cmp    %rdi,%r10
   11378:	jbe    1244b <native_feature_probe::main+0x19cb>
   1137e:	mov    0x20(%r11),%rcx
   11382:	lea    (%rdi,%rdi,2),%rsi
   11386:	mov    %rcx,0x70(%rsp)
   1138b:	mov    %rsi,0x2c0(%rsp)
   11393:	cmpb   $0x0,(%rcx,%rsi,4)
   11397:	jne    12443 <native_feature_probe::main+0x19c3>
   1139d:	lea    0x1(%rax),%rsi
   113a1:	movzbl (%r8,%rax,1),%ebx
   113a6:	movzbl %bl,%r13d
   113aa:	lea    (%rsi,%r13,1),%rcx
   113ae:	cmp    %rax,%rcx
   113b1:	setbe  %al
   113b4:	mov    %rcx,0x10(%rsp)
   113b9:	cmp    %r9,%rcx
   113bc:	seta   %cl
   113bf:	or     %al,%cl
   113c1:	jne    117b5 <native_feature_probe::main+0xd35>
   113c7:	mov    %r10,0x68(%rsp)
   113cc:	add    %r8,%rsi
   113cf:	lea    0x180(%rsp),%rdi
   113d7:	mov    %r13,%rdx
   113da:	mov    %r11,0x48(%rsp)
   113df:	call   *0x40df3(%rip)        # 521d8 <memcpy@GLIBC_2.14>
   113e5:	mov    0x48(%rsp),%r10
   113ea:	mov    0x10(%r10),%r12
   113ee:	mov    %r12,%rax
   113f1:	shr    $0x20,%rax
   113f5:	jne    12471 <native_feature_probe::main+0x19f1>
   113fb:	mov    (%r10),%rsi
   113fe:	mov    %rsi,%rax
   11401:	sub    %r12,%rax
   11404:	cmp    %r13,%rax
   11407:	mov    %r13,%rdx
   1140a:	jb     1170c <native_feature_probe::main+0xc8c>
   11410:	test   %bl,%bl
   11412:	je     11434 <native_feature_probe::main+0x9b4>
   11414:	mov    0x8(%r10),%rdi
   11418:	add    %r12,%rdi
   1141b:	lea    0x180(%rsp),%rsi
   11423:	mov    %rdx,%r13
   11426:	call   *0x40dac(%rip)        # 521d8 <memcpy@GLIBC_2.14>
   1142c:	mov    %r13,%rdx
   1142f:	mov    0x48(%rsp),%r10
   11434:	or     %r14d,%r15d
   11437:	or     0x78(%rsp),%r15d
   1143c:	mov    0x70(%rsp),%rax
   11441:	mov    0x2c0(%rsp),%rcx
   11449:	lea    (%rax,%rcx,4),%rax
   1144d:	mov    %r12,%rcx
   11450:	add    %rdx,%rcx
   11453:	mov    %rcx,0x10(%r10)
   11457:	movl   $0x1,(%rax)
   1145d:	mov    %r12d,0x4(%rax)
   11461:	mov    %bl,0x8(%rax)
   11464:	cmp    $0x1,%r15d
   11468:	jne    11515 <native_feature_probe::main+0xa95>
   1146e:	mov    0x8(%rsp),%r12
   11473:	mov    0x10(%rsp),%rbx
   11478:	mov    0x88(%rsp),%rdi
   11480:	add    $0x30,%rdi
   11484:	mov    0x80(%rsp),%r9
   1148c:	inc    %r9
   1148f:	cmp    $0xc0,%rdi
   11496:	mov    0x28(%rsp),%rdx
   1149b:	mov    0x30(%rsp),%rsi
   114a0:	mov    $0x3,%r8d
   114a6:	jne    110ef <native_feature_probe::main+0x66f>
   114ac:	jmp    11815 <native_feature_probe::main+0xd95>
   114b1:	mov    %rbx,%r12
   114b4:	add    %rbp,%r12
   114b7:	jb     123d7 <native_feature_probe::main+0x1957>
   114bd:	mov    0x20(%r11),%rdx
   114c1:	mov    $0x4,%r8d
   114c7:	mov    $0xc,%r9d
   114cd:	lea    0x180(%rsp),%rdi
   114d5:	mov    %r12,%rcx
   114d8:	mov    %r11,%r13
   114db:	call   12600 <<alloc::raw_vec::RawVecInner>::finish_grow>
   114e0:	cmpl   $0x1,0x180(%rsp)
   114e8:	je     123d7 <native_feature_probe::main+0x1957>
   114ee:	mov    0x188(%rsp),%rax
   114f6:	mov    %rax,0x20(%r13)
   114fa:	mov    %r12,0x18(%r13)
   114fe:	mov    %r13,%r11
   11501:	mov    %rbp,%r13
   11504:	mov    %rbp,%r10
   11507:	sub    %rbx,%r13
   1150a:	ja     111c6 <native_feature_probe::main+0x746>
   11510:	jmp    1127e <native_feature_probe::main+0x7fe>
   11515:	lea    -0x1(%rbp),%r14
   11519:	mov    0x8(%rsp),%r12
   1151e:	mov    0x10(%rsp),%rbx
   11523:	mov    %rbx,%rsi
   11526:	add    0x60(%rsp),%rsi
   1152b:	setb   %al
   1152e:	cmp    0x30(%rsp),%rsi
   11533:	seta   %cl
   11536:	or     %al,%cl
   11538:	jne    117b5 <native_feature_probe::main+0xd35>
   1153e:	mov    0x28(%rsp),%rdi
   11543:	movzwl (%rdi,%rbx,1),%eax
   11547:	rol    $0x8,%ax
   1154b:	movzwl %ax,%ecx
   1154e:	cmpb   $0x0,0x58(%rsp)
   11553:	je     1155f <native_feature_probe::main+0xadf>
   11555:	movzbl 0x2(%rdi,%rbx,1),%eax
   1155a:	shl    $0x8,%ecx
   1155d:	or     %eax,%ecx
   1155f:	add    0x38(%rsp),%rsi
   11564:	mov    0x30(%rsp),%rdi
   11569:	cmp    %rdi,%rsi
   1156c:	jae    117b5 <native_feature_probe::main+0xd35>
   11572:	lea    0x1(%rsi),%rax
   11576:	cmp    %rdi,%rax
   11579:	jae    117b5 <native_feature_probe::main+0xd35>
   1157f:	mov    0x28(%rsp),%rax
   11584:	movzbl (%rax,%rsi,1),%r15d
   11589:	movzbl 0x1(%rax,%rsi,1),%eax
   1158e:	cmp    %r15b,%al
   11591:	ja     12443 <native_feature_probe::main+0x19c3>
   11597:	mov    %ecx,%edi
   11599:	cmp    %ebp,%edi
   1159b:	jae    12443 <native_feature_probe::main+0x19c3>
   115a1:	cmp    %rax,%rdx
   115a4:	jb     12443 <native_feature_probe::main+0x19c3>
   115aa:	cmp    %rdi,0x68(%rsp)
   115af:	jbe    12450 <native_feature_probe::main+0x19d0>
   115b5:	mov    0x20(%r10),%r9
   115b9:	lea    (%rdi,%rdi,2),%rbx
   115bd:	cmpb   $0x0,(%r9,%rbx,4)
   115c2:	jne    12443 <native_feature_probe::main+0x19c3>
   115c8:	movzbl %r15b,%r8d
   115cc:	add    $0x2,%rsi
   115d0:	mov    %r8,%rdx
   115d3:	sub    %rax,%rdx
   115d6:	mov    %rsi,%rdi
   115d9:	add    %rdx,%rdi
   115dc:	setb   %cl
   115df:	mov    %rdi,0x10(%rsp)
   115e4:	cmp    0x30(%rsp),%rdi
   115e9:	seta   %dil
   115ed:	or     %cl,%dil
   115f0:	jne    117b5 <native_feature_probe::main+0xd35>
   115f6:	mov    %r9,0x78(%rsp)
   115fb:	mov    %r8,%r13
   115fe:	lea    (%rsp,%rax,1),%rdi
   11602:	add    $0x180,%rdi
   11609:	add    0x28(%rsp),%rsi
   1160e:	call   *0x40bc4(%rip)        # 521d8 <memcpy@GLIBC_2.14>
   11614:	mov    0x48(%rsp),%r10
   11619:	mov    0x10(%r10),%r12
   1161d:	mov    %r12,%rax
   11620:	shr    $0x20,%rax
   11624:	jne    12471 <native_feature_probe::main+0x19f1>
   1162a:	mov    (%r10),%rsi
   1162d:	mov    %rsi,%rax
   11630:	sub    %r12,%rax
   11633:	mov    %r13,%rdx
   11636:	cmp    %r13,%rax
   11639:	jb     11696 <native_feature_probe::main+0xc16>
   1163b:	test   %r15b,%r15b
   1163e:	je     1165d <native_feature_probe::main+0xbdd>
   11640:	mov    0x8(%r10),%rdi
   11644:	add    %r12,%rdi
   11647:	lea    0x180(%rsp),%rsi
   1164f:	call   *0x40b83(%rip)        # 521d8 <memcpy@GLIBC_2.14>
   11655:	mov    %r13,%rdx
   11658:	mov    0x48(%rsp),%r10
   1165d:	mov    0x78(%rsp),%rax
   11662:	lea    (%rax,%rbx,4),%rax
   11666:	mov    %r12,%rcx
   11669:	add    %rdx,%rcx
   1166c:	mov    %rcx,0x10(%r10)
   11670:	movl   $0x1,(%rax)
   11676:	mov    %r12d,0x4(%rax)
   1167a:	mov    %r15b,0x8(%rax)
   1167e:	dec    %r14
   11681:	mov    0x8(%rsp),%r12
   11686:	mov    0x10(%rsp),%rbx
   1168b:	jne    11523 <native_feature_probe::main+0xaa3>
   11691:	jmp    11478 <native_feature_probe::main+0x9f8>
   11696:	lea    (%r12,%rdx,1),%rax
   1169a:	lea    (%rsi,%rsi,1),%rcx
   1169e:	cmp    %rcx,%rax
   116a1:	cmova  %rax,%rcx
   116a5:	cmp    $0x9,%rcx
   116a9:	mov    $0x8,%eax
   116ae:	cmovb  %rax,%rcx
   116b2:	mov    0x8(%r10),%rdx
   116b6:	mov    $0x1,%r8d
   116bc:	mov    $0x1,%r9d
   116c2:	lea    0x2d0(%rsp),%rdi
   116ca:	mov    %rcx,0x70(%rsp)
   116cf:	call   12600 <<alloc::raw_vec::RawVecInner>::finish_grow>
   116d4:	cmpl   $0x1,0x2d0(%rsp)
   116dc:	je     12471 <native_feature_probe::main+0x19f1>
   116e2:	mov    0x2d8(%rsp),%rax
   116ea:	mov    0x48(%rsp),%r10
   116ef:	mov    %rax,0x8(%r10)
   116f3:	mov    0x70(%rsp),%rax
   116f8:	mov    %rax,(%r10)
   116fb:	mov    %r13,%rdx
   116fe:	test   %r15b,%r15b
   11701:	jne    11640 <native_feature_probe::main+0xbc0>
   11707:	jmp    1165d <native_feature_probe::main+0xbdd>
   1170c:	mov    %rdx,0x2b8(%rsp)
   11714:	lea    (%r12,%rdx,1),%rax
   11718:	lea    (%rsi,%rsi,1),%rcx
   1171c:	cmp    %rcx,%rax
   1171f:	cmova  %rax,%rcx
   11723:	cmp    $0x9,%rcx
   11727:	mov    $0x8,%eax
   1172c:	cmovb  %rax,%rcx
   11730:	mov    0x8(%r10),%rdx
   11734:	mov    $0x1,%r8d
   1173a:	mov    $0x1,%r9d
   11740:	lea    0x2d0(%rsp),%rdi
   11748:	mov    %rcx,0x2b0(%rsp)
   11750:	mov    %r10,%r13
   11753:	call   12600 <<alloc::raw_vec::RawVecInner>::finish_grow>
   11758:	cmpb   $0x0,0x2d0(%rsp)
   11760:	jne    12471 <native_feature_probe::main+0x19f1>
   11766:	mov    0x2d8(%rsp),%rax
   1176e:	mov    %rax,0x8(%r13)
   11772:	mov    0x2b0(%rsp),%rax
   1177a:	mov    %rax,0x0(%r13)
   1177e:	mov    %r13,%r10
   11781:	mov    0x2b8(%rsp),%rdx
   11789:	test   %bl,%bl
   1178b:	jne    11414 <native_feature_probe::main+0x994>
   11791:	jmp    11434 <native_feature_probe::main+0x9b4>
   11796:	lea    0x18(%r11),%rdi
   1179a:	mov    %rbx,%rsi
   1179d:	mov    %r13,%rdx
   117a0:	mov    %r11,%r12
   117a3:	call   10920 <<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>>
   117a8:	mov    0x28(%r12),%r10
   117ad:	mov    %r12,%r11
   117b0:	jmp    111d5 <native_feature_probe::main+0x755>
   117b5:	xor    %ebp,%ebp
   117b7:	mov    0x18(%rsp),%r14
   117bc:	lea    0xc0(%rsp),%rdi
   117c4:	call   107b0 <core::ptr::drop_glue::<native_feature_probe::codec::Names>>
   117c9:	mov    %bpl,0x180(%rsp)
   117d1:	lea    -0x8891(%rip),%rdi        # 8f47 <core::unicode::unicode_data::grapheme_extend::SHORT_OFFSET_RUNS+0x9fb>
   117d8:	lea    0x3ed99(%rip),%rcx        # 50578 <__frame_dummy_init_array_entry+0x168>
   117df:	lea    0x3ec9a(%rip),%r8        # 50480 <__frame_dummy_init_array_entry+0x70>
   117e6:	lea    0x180(%rsp),%rdx
   117ee:	mov    $0x2b,%esi
   117f3:	call   16780 <core::result::unwrap_failed>
   117f8:	jmp    1246f <native_feature_probe::main+0x19ef>
   117fd:	mov    %r12,%rbp
   11800:	mov    0x180(%rsp),%rcx
   11808:	mov    0x188(%rsp),%rbx
   11810:	jmp    10c02 <native_feature_probe::main+0x182>
   11815:	mov    0xc0(%rsp),%rbx
   1181d:	movzbl 0xc8(%rsp),%ebp
   11825:	lea    0xc9(%rsp),%rsi
   1182d:	lea    0x2d0(%rsp),%rdi
   11835:	mov    $0xb7,%edx
   1183a:	call   *0x40998(%rip)        # 521d8 <memcpy@GLIBC_2.14>
   11840:	cmp    $0xffffffffffffffff,%rbx
   11844:	je     1247e <native_feature_probe::main+0x19fe>
   1184a:	mov    %rbx,0x180(%rsp)
   11852:	mov    %bpl,0x188(%rsp)
   1185a:	lea    0x189(%rsp),%rdi
   11862:	lea    0x2d0(%rsp),%r14
   1186a:	mov    $0xb7,%edx
   1186f:	mov    %r14,%rsi
   11872:	call   *0x40960(%rip)        # 521d8 <memcpy@GLIBC_2.14>
   11878:	cmpq   $0x0,0x50(%rsp)
   1187e:	je     1188b <native_feature_probe::main+0xe0b>
   11880:	mov    0x28(%rsp),%rdi
   11885:	call   *0x4092d(%rip)        # 521b8 <free@GLIBC_2.2.5>
   1188b:	movq   $0x0,0xb8(%rsp)
   11897:	mov    0x2a0(%rsp),%rsi
   1189f:	test   %rsi,%rsi
   118a2:	mov    0x20(%rsp),%r13
   118a7:	je     12463 <native_feature_probe::main+0x19e3>
   118ad:	mov    0x288(%rsp),%rcx
   118b5:	mov    %rcx,%rax
   118b8:	or     %rsi,%rax
   118bb:	shr    $0x20,%rax
   118bf:	je     118ce <native_feature_probe::main+0xe4e>
   118c1:	mov    %rcx,%rax
   118c4:	xor    %edx,%edx
   118c6:	div    %rsi
   118c9:	mov    %rax,%r15
   118cc:	jmp    118d7 <native_feature_probe::main+0xe57>
   118ce:	mov    %ecx,%eax
   118d0:	xor    %edx,%edx
   118d2:	div    %esi
   118d4:	mov    %eax,%r15d
   118d7:	cmp    %rcx,%rsi
   118da:	jbe    11f30 <native_feature_probe::main+0x14b0>
   118e0:	movq   $0x3e8,0x2c8(%rsp)
   118ec:	mov    %r15,0x2d0(%rsp)
   118f4:	lea    0x2d0(%rsp),%rax
   118fc:	mov    %rax,0xc0(%rsp)
   11904:	lea    0x3245(%rip),%rcx        # 14b50 <<usize as core::fmt::Display>::fmt>
   1190b:	mov    %rcx,0xc8(%rsp)
   11913:	lea    0xb8(%rsp),%rax
   1191b:	mov    %rax,0xd0(%rsp)
   11923:	mov    %rcx,0xd8(%rsp)
   1192b:	lea    0x2c8(%rsp),%rax
   11933:	mov    %rax,0xe0(%rsp)
   1193b:	mov    %rcx,0xe8(%rsp)
   11943:	lea    -0xb688(%rip),%rdi        # 62c2 <GCC_except_table421+0x1efe>
   1194a:	lea    0xc0(%rsp),%rsi
   11952:	mov    0x8(%rsp),%r12
   11957:	call   4e3d0 <std::io::stdio::_print>
   1195c:	lea    0xc0(%rsp),%rbp
   11964:	lea    0x280(%rsp),%r14
   1196c:	lea    0x3ebcd(%rip),%rax        # 50540 <__frame_dummy_init_array_entry+0x130>
   11973:	mov    %rax,0x38(%rsp)
   11978:	xor    %eax,%eax
   1197a:	mov    %rax,0x90(%rsp)
   11982:	inc    %rax
   11985:	mov    %rax,0x50(%rsp)
   1198a:	xor    %edx,%edx
   1198c:	mov    0x90(%rsp),%r15
   11994:	mov    %r15d,%eax
   11997:	lea    (%r15,%rdx,1),%rcx
   1199b:	mov    %rdx,0x28(%rsp)
   119a0:	sub    %rdx,%r15
   119a3:	add    $0x2,%r15
   119a7:	test   $0x1,%al
   119a9:	cmove  %rcx,%r15
   119ad:	mov    %r15,%rax
   119b0:	movabs $0xaaaaaaaaaaaaaaab,%rcx
   119ba:	mul    %rcx
   119bd:	mov    %rdx,%rbx
   119c0:	mov    0x42391(%rip),%rax        # 53d58 <native_feature_probe::ALLOCS>
   119c7:	mov    %rax,0x58(%rsp)
   119cc:	mov    0x4237d(%rip),%rax        # 53d50 <native_feature_probe::BYTES>
   119d3:	mov    %rax,0x80(%rsp)
   119db:	call   49bc0 <<std::sys::pal::unix::time::Timespec>::now>
   119e0:	mov    %rax,0x60(%rsp)
   119e5:	mov    %edx,0x88(%rsp)
   119ec:	mov    0x2a0(%rsp),%rsi
   119f4:	test   %rsi,%rsi
   119f7:	je     12463 <native_feature_probe::main+0x19e3>
   119fd:	mov    0x288(%rsp),%rcx
   11a05:	mov    %rcx,%rax
   11a08:	or     %rsi,%rax
   11a0b:	shr    $0x20,%rax
   11a0f:	je     11a1e <native_feature_probe::main+0xf9e>
   11a11:	mov    %rcx,%rax
   11a14:	xor    %edx,%edx
   11a16:	div    %rsi
   11a19:	mov    %rax,%r12
   11a1c:	jmp    11a27 <native_feature_probe::main+0xfa7>
   11a1e:	mov    %ecx,%eax
   11a20:	xor    %edx,%edx
   11a22:	div    %esi
   11a24:	mov    %eax,%r12d
   11a27:	shr    $1,%rbx
   11a2a:	lea    (%rbx,%rbx,2),%rax
   11a2e:	sub    %rax,%r15
   11a31:	cmp    %rcx,%rsi
   11a34:	jbe    11c15 <native_feature_probe::main+0x1195>
   11a3a:	mov    $0x3e8,%eax
   11a3f:	nop
   11a40:	movq   $0x0,0xc0(%rsp)
   11a4c:	dec    %rax
   11a4f:	jne    11a40 <native_feature_probe::main+0xfc0>
   11a51:	movq   $0x0,0x10(%rsp)
   11a5a:	mov    0x8(%rsp),%r12
   11a5f:	mov    0x20(%rsp),%r13
   11a64:	call   49bc0 <<std::sys::pal::unix::time::Timespec>::now>
   11a69:	mov    %rax,0xa0(%rsp)
   11a71:	mov    %edx,0xa8(%rsp)
   11a78:	mov    0x60(%rsp),%rax
   11a7d:	mov    %rax,0x2d0(%rsp)
   11a85:	mov    0x88(%rsp),%eax
   11a8c:	mov    %eax,0x2d8(%rsp)
   11a93:	mov    %rbp,%rdi
   11a96:	lea    0xa0(%rsp),%rsi
   11a9e:	lea    0x2d0(%rsp),%rdx
   11aa6:	call   49af0 <<std::sys::pal::unix::time::Timespec>::sub_timespec>
   11aab:	mov    $0x3b9aca00,%eax
   11ab0:	mulq   0xc8(%rsp)
   11ab8:	mov    0xd0(%rsp),%ecx
   11abf:	add    %rcx,%rax
   11ac2:	adc    $0x0,%rdx
   11ac6:	cmpb   $0x0,0xc0(%rsp)
   11ace:	mov    $0x0,%ecx
   11ad3:	cmovne %rcx,%rax
   11ad7:	cmovne %rcx,%rdx
   11adb:	mov    0x42276(%rip),%rcx        # 53d58 <native_feature_probe::ALLOCS>
   11ae2:	sub    0x58(%rsp),%rcx
   11ae7:	mov    0x42262(%rip),%rsi        # 53d50 <native_feature_probe::BYTES>
   11aee:	sub    0x80(%rsp),%rsi
   11af6:	mov    %rdx,0x2d8(%rsp)
   11afe:	mov    %rax,0x2d0(%rsp)
   11b06:	mov    %rcx,0x98(%rsp)
   11b0e:	mov    %rsi,0x40(%rsp)
   11b13:	mov    0x10(%rsp),%rax
   11b18:	mov    %rax,0xa0(%rsp)
   11b20:	mov    0x90(%rsp),%rax
   11b28:	or     0x28(%rsp),%rax
   11b2d:	je     11b40 <native_feature_probe::main+0x10c0>
   11b2f:	mov    $0x3,%esi
   11b34:	lea    -0x91da(%rip),%rdi        # 8961 <core::unicode::unicode_data::grapheme_extend::SHORT_OFFSET_RUNS+0x415>
   11b3b:	call   4e3d0 <std::io::stdio::_print>
   11b40:	shl    $0x4,%r15
   11b44:	lea    0x3e965(%rip),%rax        # 504b0 <__frame_dummy_init_array_entry+0xa0>
   11b4b:	add    %rax,%r15
   11b4e:	lea    0x90(%rsp),%rax
   11b56:	mov    %rax,0xc0(%rsp)
   11b5e:	lea    0x2feb(%rip),%rcx        # 14b50 <<usize as core::fmt::Display>::fmt>
   11b65:	mov    %rcx,0xc8(%rsp)
   11b6d:	mov    %r15,0xd0(%rsp)
   11b75:	lea    0x1144(%rip),%rax        # 12cc0 <<&str as core::fmt::Display>::fmt>
   11b7c:	mov    %rax,0xd8(%rsp)
   11b84:	lea    0x2d0(%rsp),%rax
   11b8c:	mov    %rax,0xe0(%rsp)
   11b94:	lea    0x4f95(%rip),%rax        # 16b30 <<u128 as core::fmt::Display>::fmt>
   11b9b:	mov    %rax,0xe8(%rsp)
   11ba3:	lea    0x98(%rsp),%rax
   11bab:	mov    %rax,0xf0(%rsp)
   11bb3:	mov    %rcx,0xf8(%rsp)
   11bbb:	lea    0x40(%rsp),%rax
   11bc0:	mov    %rax,0x100(%rsp)
   11bc8:	mov    %rcx,0x108(%rsp)
   11bd0:	lea    0xa0(%rsp),%rax
   11bd8:	mov    %rax,0x110(%rsp)
   11be0:	lea    0x5a79(%rip),%rax        # 17660 <<u64 as core::fmt::Display>::fmt>
   11be7:	mov    %rax,0x118(%rsp)
   11bef:	lea    -0xa762(%rip),%rdi        # 7494 <GCC_except_table421+0x30d0>
   11bf6:	mov    %rbp,%rsi
   11bf9:	call   4e3d0 <std::io::stdio::_print>
   11bfe:	mov    0x28(%rsp),%rdx
   11c03:	inc    %rdx
   11c06:	cmp    $0x3,%rdx
   11c0a:	jne    1198c <native_feature_probe::main+0xf0c>
   11c10:	jmp    11ecb <native_feature_probe::main+0x144b>
   11c15:	movq   $0x0,0x10(%rsp)
   11c1e:	xor    %eax,%eax
   11c20:	jmp    11c40 <native_feature_probe::main+0x11c0>
   11c22:	mov    0x10(%rsp),%rax
   11c27:	mov    %rax,0xc0(%rsp)
   11c2f:	mov    0x30(%rsp),%rax
   11c34:	cmp    $0x3e8,%rax
   11c3a:	je     11a5a <native_feature_probe::main+0xfda>
   11c40:	inc    %rax
   11c43:	mov    %rax,0x30(%rsp)
   11c48:	xor    %r13d,%r13d
   11c4b:	jmp    11c68 <native_feature_probe::main+0x11e8>
   11c4d:	mov    0x10(%rsp),%rax
   11c52:	add    %r13,%rax
   11c55:	inc    %rax
   11c58:	mov    %rax,0x10(%rsp)
   11c5d:	nopl   (%rax)
   11c60:	inc    %r13
   11c63:	cmp    %r12,%r13
   11c66:	jae    11c22 <native_feature_probe::main+0x11a2>
   11c68:	mov    %r14,0xc0(%rsp)
   11c70:	mov    0xc0(%rsp),%rcx
   11c78:	mov    0x20(%rcx),%rbx
   11c7c:	mov    %r13,%rax
   11c7f:	mul    %rbx
   11c82:	jo     1225a <native_feature_probe::main+0x17da>
   11c88:	mov    %rax,%rdx
   11c8b:	add    %rbx,%rdx
   11c8e:	jb     1225a <native_feature_probe::main+0x17da>
   11c94:	cmp    0x8(%rcx),%rdx
   11c98:	ja     1225a <native_feature_probe::main+0x17da>
   11c9e:	add    (%rcx),%rax
   11ca1:	movzwl 0x28(%rcx),%ecx
   11ca5:	test   %r15,%r15
   11ca8:	je     11d40 <native_feature_probe::main+0x12c0>
   11cae:	movzwl %cx,%ecx
   11cb1:	cmp    $0x1,%r15
   11cb5:	jne    11dc0 <native_feature_probe::main+0x1340>
   11cbb:	xor    %esi,%esi
   11cbd:	cmp    $0x190,%ecx
   11cc3:	sete   %sil
   11cc7:	lea    0x1c(%rsi),%rdi
   11ccb:	or     $0x1e,%rsi
   11ccf:	cmp    %rbx,%rsi
   11cd2:	ja     12273 <native_feature_probe::main+0x17f3>
   11cd8:	lea    0x4(%rdi),%rdx
   11cdc:	cmp    %rbx,%rdx
   11cdf:	ja     12285 <native_feature_probe::main+0x1805>
   11ce5:	xor    %edx,%edx
   11ce7:	cmp    $0x190,%ecx
   11ced:	sete   %dl
   11cf0:	testb  $0x8,0x7(%rax,%rdx,1)
   11cf5:	jne    11c60 <native_feature_probe::main+0x11e0>
   11cfb:	movzwl (%rax,%rdi,1),%ecx
   11cff:	rol    $0x8,%cx
   11d03:	add    $0xfffff830,%ecx
   11d09:	movzwl %cx,%ecx
   11d0c:	cmp    $0x7d0,%ecx
   11d12:	ja     11c60 <native_feature_probe::main+0x11e0>
   11d18:	movzwl (%rax,%rsi,1),%eax
   11d1c:	rol    $0x8,%ax
   11d20:	add    $0xfffff830,%eax
   11d25:	movzwl %ax,%eax
   11d28:	cmp    $0x7d1,%eax
   11d2d:	jb     11c4d <native_feature_probe::main+0x11cd>
   11d33:	jmp    11c60 <native_feature_probe::main+0x11e0>
   11d38:	nopl   0x0(%rax,%rax,1)
   11d40:	mov    %rbp,%rdi
   11d43:	mov    %rax,%rsi
   11d46:	mov    %rbx,%rdx
   11d49:	call   12760 <native_feature_probe::codec::decode_entry>
   11d4e:	testb  $0x8,0xcc(%rsp)
   11d56:	jne    11c60 <native_feature_probe::main+0x11e0>
   11d5c:	cmpb   $0x0,0xfd(%rsp)
   11d64:	jne    11c60 <native_feature_probe::main+0x11e0>
   11d6a:	cmpb   $0x0,0xfe(%rsp)
   11d72:	jne    11c60 <native_feature_probe::main+0x11e0>
   11d78:	mov    0xf4(%rsp),%eax
   11d7f:	mov    $0xfffff830,%ecx
   11d84:	add    %ecx,%eax
   11d86:	movzwl %ax,%eax
   11d89:	cmp    $0x7d1,%eax
   11d8e:	jae    11c60 <native_feature_probe::main+0x11e0>
   11d94:	movzwl 0xf6(%rsp),%eax
   11d9c:	add    $0xfffff830,%eax
   11da1:	movzwl %ax,%eax
   11da4:	cmp    $0x7d0,%eax
   11da9:	jbe    11c4d <native_feature_probe::main+0x11cd>
   11daf:	jmp    11c60 <native_feature_probe::main+0x11e0>
   11db4:	data16 data16 cs nopw 0x0(%rax,%rax,1)
   11dc0:	mov    $0x6,%edi
   11dc5:	cmp    $0x190,%ecx
   11dcb:	jne    11ddc <native_feature_probe::main+0x135c>
   11dcd:	mov    $0x7,%edi
   11dd2:	cmp    $0x7,%rbx
   11dd6:	jb     123b4 <native_feature_probe::main+0x1934>
   11ddc:	lea    0x2(%rdi),%rsi
   11de0:	cmp    %rbx,%rsi
   11de3:	ja     1227c <native_feature_probe::main+0x17fc>
   11de9:	testb  $0x8,0x1(%rax,%rdi,1)
   11dee:	jne    11c60 <native_feature_probe::main+0x11e0>
   11df4:	xor    %esi,%esi
   11df6:	cmp    $0x190,%ecx
   11dfc:	sete   %sil
   11e00:	lea    0x1c(%rsi),%rdi
   11e04:	or     $0x1e,%rsi
   11e08:	cmp    %rbx,%rsi
   11e0b:	ja     12273 <native_feature_probe::main+0x17f3>
   11e11:	lea    0x4(%rdi),%rcx
   11e15:	cmp    %rbx,%rcx
   11e18:	ja     122c9 <native_feature_probe::main+0x1849>
   11e1e:	movzwl (%rax,%rdi,1),%ecx
   11e22:	rol    $0x8,%cx
   11e26:	movzwl %cx,%edx
   11e29:	and    $0xfff,%ecx
   11e2f:	cmp    $0x7000,%edx
   11e35:	setae  %dil
   11e39:	cmp    $0xfa1,%ecx
   11e3f:	setae  %r8b
   11e43:	or     %dil,%r8b
   11e46:	jne    11c60 <native_feature_probe::main+0x11e0>
   11e4c:	cmp    $0x1000,%edx
   11e52:	setb   %dl
   11e55:	test   %cx,%cx
   11e58:	setne  %dil
   11e5c:	and    %dl,%dil
   11e5f:	movzwl %cx,%ecx
   11e62:	cmp    $0x7d0,%ecx
   11e68:	setae  %cl
   11e6b:	and    %dil,%cl
   11e6e:	cmp    $0x1,%cl
   11e71:	jne    11c60 <native_feature_probe::main+0x11e0>
   11e77:	movzwl (%rax,%rsi,1),%eax
   11e7b:	rol    $0x8,%ax
   11e7f:	movzwl %ax,%ecx
   11e82:	and    $0xfff,%eax
   11e87:	cmp    $0x7000,%ecx
   11e8d:	setae  %dl
   11e90:	cmp    $0xfa1,%eax
   11e95:	setae  %sil
   11e99:	or     %dl,%sil
   11e9c:	jne    11c60 <native_feature_probe::main+0x11e0>
   11ea2:	cmp    $0x1000,%ecx
   11ea8:	setb   %cl
   11eab:	test   %ax,%ax
   11eae:	setne  %dl
   11eb1:	and    %cl,%dl
   11eb3:	movzwl %ax,%eax
   11eb6:	cmp    $0x7d0,%eax
   11ebb:	setae  %al
   11ebe:	test   %al,%dl
   11ec0:	jne    11c4d <native_feature_probe::main+0x11cd>
   11ec6:	jmp    11c60 <native_feature_probe::main+0x11e0>
   11ecb:	mov    0x50(%rsp),%rax
   11ed0:	cmp    $0x3,%rax
   11ed4:	jne    1197a <native_feature_probe::main+0xefa>
   11eda:	lea    -0xa865(%rip),%rdi        # 767c <GCC_except_table421+0x32b8>
   11ee1:	mov    $0x7,%esi
   11ee6:	call   4e3d0 <std::io::stdio::_print>
   11eeb:	lea    0x180(%rsp),%rdi
   11ef3:	call   107b0 <core::ptr::drop_glue::<native_feature_probe::codec::Names>>
   11ef8:	test   %r13,%r13
   11efb:	je     11f08 <native_feature_probe::main+0x1488>
   11efd:	mov    0x8(%rsp),%rdi
   11f02:	call   *0x402b0(%rip)        # 521b8 <free@GLIBC_2.2.5>
   11f08:	cmpq   $0x0,0xb0(%rsp)
   11f11:	je     11f1e <native_feature_probe::main+0x149e>
   11f13:	mov    0x18(%rsp),%rdi
   11f18:	call   *0x4029a(%rip)        # 521b8 <free@GLIBC_2.2.5>
   11f1e:	add    $0x388,%rsp
   11f25:	pop    %rbx
   11f26:	pop    %r12
   11f28:	pop    %r13
   11f2a:	pop    %r14
   11f2c:	pop    %r15
   11f2e:	pop    %rbp
   11f2f:	ret
   11f30:	movq   $0x0,0x10(%rsp)
   11f39:	lea    0x3e5a0(%rip),%rax        # 504e0 <__frame_dummy_init_array_entry+0xd0>
   11f40:	mov    %rax,0x38(%rsp)
   11f45:	lea    0x3e5ac(%rip),%rax        # 504f8 <__frame_dummy_init_array_entry+0xe8>
   11f4c:	mov    %rax,0x30(%rsp)
   11f51:	lea    0x40(%rsp),%rax
   11f56:	mov    %rax,0x28(%rsp)
   11f5b:	xor    %ebp,%ebp
   11f5d:	mov    %rbp,0xa0(%rsp)
   11f65:	mov    0x2a0(%rsp),%rbx
   11f6d:	mov    %rbp,%rax
   11f70:	mul    %rbx
   11f73:	jo     1225f <native_feature_probe::main+0x17df>
   11f79:	mov    %rax,%r12
   11f7c:	add    %rbx,%rax
   11f7f:	jb     1225f <native_feature_probe::main+0x17df>
   11f85:	cmp    0x288(%rsp),%rax
   11f8d:	ja     1225a <native_feature_probe::main+0x17da>
   11f93:	add    0x280(%rsp),%r12
   11f9b:	movzwl 0x2a8(%rsp),%r13d
   11fa4:	lea    0xc0(%rsp),%rdi
   11fac:	mov    %r12,%rsi
   11faf:	mov    %rbx,%rdx
   11fb2:	mov    %r13d,%ecx
   11fb5:	call   12760 <native_feature_probe::codec::decode_entry>
   11fba:	movzwl 0xf4(%rsp),%ecx
   11fc2:	movzbl 0xcc(%rsp),%eax
   11fca:	and    $0x8,%al
   11fcc:	or     0xfd(%rsp),%al
   11fd3:	or     0xfe(%rsp),%al
   11fda:	movzwl 0xf6(%rsp),%eax
   11fe2:	sete   %dl
   11fe5:	add    $0xfffff830,%ecx
   11feb:	movzwl %cx,%ecx
   11fee:	cmp    $0x7d1,%ecx
   11ff4:	setb   %cl
   11ff7:	and    %dl,%cl
   11ff9:	cmp    $0x1,%cl
   11ffc:	jne    12012 <native_feature_probe::main+0x1592>
   11ffe:	lea    -0x7d0(%rax),%edx
   12004:	movzwl %dx,%edx
   12007:	cmp    $0x7d1,%edx
   1200d:	setb   %dl
   12010:	jmp    12014 <native_feature_probe::main+0x1594>
   12012:	xor    %edx,%edx
   12014:	mov    %dl,0x40(%rsp)
   12018:	movzwl %r13w,%r8d
   1201c:	xor    %esi,%esi
   1201e:	cmp    $0x190,%r8d
   12025:	sete   %sil
   12029:	lea    0x1c(%rsi),%rdi
   1202d:	or     $0x1e,%rsi
   12031:	cmp    %rbx,%rsi
   12034:	ja     12273 <native_feature_probe::main+0x17f3>
   1203a:	lea    0x4(%rdi),%r9
   1203e:	cmp    %rbx,%r9
   12041:	mov    0x20(%rsp),%r13
   12046:	ja     1235b <native_feature_probe::main+0x18db>
   1204c:	xor    %r9d,%r9d
   1204f:	cmp    $0x190,%r8d
   12056:	sete   %r9b
   1205a:	movzwl (%r12,%rdi,1),%edi
   1205f:	rol    $0x8,%di
   12063:	movzwl 0x6(%r12,%r9,1),%r8d
   12069:	test   $0x800,%r8d
   12070:	jne    120b8 <native_feature_probe::main+0x1638>
   12072:	lea    -0x7d0(%rdi),%r9d
   12079:	movzwl %r9w,%r9d
   1207d:	cmp    $0x7d1,%r9d
   12084:	jae    120b8 <native_feature_probe::main+0x1638>
   12086:	movzwl (%r12,%rsi,1),%r9d
   1208b:	rol    $0x8,%r9w
   12090:	add    $0xfffff830,%r9d
   12097:	movzwl %r9w,%r9d
   1209b:	cmp    $0x7d1,%r9d
   120a2:	setb   %r9b
   120a6:	setb   0x2d0(%rsp)
   120ae:	cmp    %r9b,%dl
   120b1:	je     120c8 <native_feature_probe::main+0x1648>
   120b3:	jmp    12231 <native_feature_probe::main+0x17b1>
   120b8:	movb   $0x0,0x2d0(%rsp)
   120c0:	test   %dl,%dl
   120c2:	jne    12231 <native_feature_probe::main+0x17b1>
   120c8:	test   %cl,%cl
   120ca:	je     120f3 <native_feature_probe::main+0x1673>
   120cc:	lea    -0x7d0(%rax),%edx
   120d2:	movzwl %dx,%edx
   120d5:	cmp    $0x7d1,%edx
   120db:	setb   %dl
   120de:	mov    %dl,0x98(%rsp)
   120e5:	test   $0x800,%r8d
   120ec:	je     12105 <native_feature_probe::main+0x1685>
   120ee:	jmp    12183 <native_feature_probe::main+0x1703>
   120f3:	xor    %edx,%edx
   120f5:	mov    %dl,0x98(%rsp)
   120fc:	test   $0x800,%r8d
   12103:	jne    12183 <native_feature_probe::main+0x1703>
   12105:	mov    %edi,%r8d
   12108:	and    $0xfff,%r8d
   1210f:	movzwl %di,%edi
   12112:	cmp    $0x7000,%edi
   12118:	setae  %r9b
   1211c:	cmp    $0xfa1,%r8d
   12123:	setae  %r10b
   12127:	or     %r9b,%r10b
   1212a:	jne    12183 <native_feature_probe::main+0x1703>
   1212c:	cmp    $0x1000,%edi
   12132:	setb   %dil
   12136:	test   %r8w,%r8w
   1213a:	setne  %r9b
   1213e:	and    %dil,%r9b
   12141:	movzwl %r8w,%edi
   12145:	cmp    $0x7d0,%edi
   1214b:	setae  %dil
   1214f:	and    %r9b,%dil
   12152:	cmp    $0x1,%dil
   12156:	jne    12183 <native_feature_probe::main+0x1703>
   12158:	movzwl (%r12,%rsi,1),%esi
   1215d:	rol    $0x8,%si
   12161:	movzwl %si,%edi
   12164:	and    $0xfff,%esi
   1216a:	cmp    $0x7000,%edi
   12170:	setb   %r8b
   12174:	cmp    $0xfa1,%esi
   1217a:	setb   %r9b
   1217e:	test   %r9b,%r8b
   12181:	jne    121ba <native_feature_probe::main+0x173a>
   12183:	movb   $0x0,0x40(%rsp)
   12188:	test   %dl,%dl
   1218a:	jne    121e8 <native_feature_probe::main+0x1768>
   1218c:	inc    %rbp
   1218f:	add    $0xfffff830,%eax
   12194:	movzwl %ax,%eax
   12197:	cmp    $0x7d1,%eax
   1219c:	setb   %al
   1219f:	and    %al,%cl
   121a1:	movzbl %cl,%eax
   121a4:	add    %rax,0xb8(%rsp)
   121ac:	cmp    %r15,%rbp
   121af:	jb     11f5d <native_feature_probe::main+0x14dd>
   121b5:	jmp    118e0 <native_feature_probe::main+0xe60>
   121ba:	cmp    $0x1000,%edi
   121c0:	setb   %dil
   121c4:	test   %si,%si
   121c7:	setne  %r8b
   121cb:	and    %dil,%r8b
   121ce:	movzwl %si,%esi
   121d1:	cmp    $0x7d0,%esi
   121d7:	setae  %sil
   121db:	and    %r8b,%sil
   121de:	mov    %sil,0x40(%rsp)
   121e3:	cmp    %sil,%dl
   121e6:	je     1218c <native_feature_probe::main+0x170c>
   121e8:	lea    0xa0(%rsp),%rax
   121f0:	mov    %rax,0x2d0(%rsp)
   121f8:	lea    0x2951(%rip),%rax        # 14b50 <<usize as core::fmt::Display>::fmt>
   121ff:	mov    %rax,0x2d8(%rsp)
   12207:	lea    0x3e302(%rip),%rax        # 50510 <__frame_dummy_init_array_entry+0x100>
   1220e:	mov    %rax,0x30(%rsp)
   12213:	lea    -0xae32(%rip),%rax        # 73e8 <GCC_except_table421+0x3024>
   1221a:	mov    %rax,0x10(%rsp)
   1221f:	lea    0x40(%rsp),%r14
   12224:	lea    0x98(%rsp),%rax
   1222c:	mov    %rax,0x28(%rsp)
   12231:	lea    0x2d0(%rsp),%rcx
   12239:	mov    0x28(%rsp),%rdi
   1223e:	mov    %r14,%rsi
   12241:	mov    0x10(%rsp),%rdx
   12246:	mov    0x30(%rsp),%r8
   1224b:	mov    0x8(%rsp),%r12
   12250:	call   108dd <core::panicking::assert_failed::<bool, bool>>
   12255:	jmp    1246f <native_feature_probe::main+0x19ef>
   1225a:	mov    0x20(%rsp),%r13
   1225f:	mov    0x38(%rsp),%rdi
   12264:	mov    0x8(%rsp),%r12
   12269:	call   155e0 <core::option::unwrap_failed>
   1226e:	jmp    1246f <native_feature_probe::main+0x19ef>
   12273:	lea    0x3e336(%rip),%rcx        # 505b0 <__frame_dummy_init_array_entry+0x1a0>
   1227a:	jmp    122d6 <native_feature_probe::main+0x1856>
   1227c:	lea    0x3e35d(%rip),%rcx        # 505e0 <__frame_dummy_init_array_entry+0x1d0>
   12283:	jmp    122d6 <native_feature_probe::main+0x1856>
   12285:	mov    %rsi,%rdi
   12288:	mov    %rdx,%rsi
   1228b:	jmp    122cf <native_feature_probe::main+0x184f>
   1228d:	mov    0x188(%rsp),%rax
   12295:	mov    %rax,0xc0(%rsp)
   1229d:	lea    -0x935d(%rip),%rdi        # 8f47 <core::unicode::unicode_data::grapheme_extend::SHORT_OFFSET_RUNS+0x9fb>
   122a4:	lea    0x3e2ad(%rip),%rcx        # 50558 <__frame_dummy_init_array_entry+0x148>
   122ab:	lea    0x3e186(%rip),%r8        # 50438 <__frame_dummy_init_array_entry+0x28>
   122b2:	lea    0xc0(%rsp),%rdx
   122ba:	mov    $0x2b,%esi
   122bf:	call   16780 <core::result::unwrap_failed>
   122c4:	jmp    1246f <native_feature_probe::main+0x19ef>
   122c9:	mov    %rsi,%rdi
   122cc:	mov    %rcx,%rsi
   122cf:	lea    0x3e2c2(%rip),%rcx        # 50598 <__frame_dummy_init_array_entry+0x188>
   122d6:	mov    %rbx,%rdx
   122d9:	mov    0x8(%rsp),%r12
   122de:	mov    0x20(%rsp),%r13
   122e3:	call   15510 <core::slice::index::slice_index_fail>
   122e8:	jmp    1246f <native_feature_probe::main+0x19ef>
   122ed:	lea    0x180(%rsp),%rdi
   122f5:	mov    $0x1,%ecx
   122fa:	mov    $0x1,%r8d
   12300:	xor    %esi,%esi
   12302:	mov    %rbp,%rdx
   12305:	call   21f70 <<alloc::raw_vec::RawVecInner<_>>::reserve::do_reserve_and_handle::<alloc::alloc::Global>>
   1230a:	mov    0x188(%rsp),%rdi
   12312:	mov    0x190(%rsp),%rbx
   1231a:	jmp    10f75 <native_feature_probe::main+0x4f5>
   1231f:	mov    0x188(%rsp),%rax
   12327:	mov    %rax,0xc0(%rsp)
   1232f:	lea    -0x93ef(%rip),%rdi        # 8f47 <core::unicode::unicode_data::grapheme_extend::SHORT_OFFSET_RUNS+0x9fb>
   12336:	lea    0x3e21b(%rip),%rcx        # 50558 <__frame_dummy_init_array_entry+0x148>
   1233d:	lea    0x3e124(%rip),%r8        # 50468 <__frame_dummy_init_array_entry+0x58>
   12344:	lea    0xc0(%rsp),%rdx
   1234c:	mov    $0x2b,%esi
   12351:	call   16780 <core::result::unwrap_failed>
   12356:	jmp    1246f <native_feature_probe::main+0x19ef>
   1235b:	mov    %rsi,%rdi
   1235e:	mov    %r9,%rsi
   12361:	jmp    122cf <native_feature_probe::main+0x184f>
   12366:	lea    0x3f57b(%rip),%rcx        # 518e8 <__frame_dummy_init_array_entry+0x14d8>
   1236d:	xor    %edi,%edi
   1236f:	mov    %rbp,%rdx
   12372:	call   15510 <core::slice::index::slice_index_fail>
   12377:	jmp    1246f <native_feature_probe::main+0x19ef>
   1237c:	lea    -0xace2(%rip),%rdi        # 76a1 <GCC_except_table421+0x32dd>
   12383:	lea    0x3e19e(%rip),%rdx        # 50528 <__frame_dummy_init_array_entry+0x118>
   1238a:	mov    $0xb,%esi
   1238f:	call   16740 <core::option::expect_failed>
   12394:	jmp    1246f <native_feature_probe::main+0x19ef>
   12399:	mov    $0x1,%edi
   1239e:	mov    %r15,%rsi
   123a1:	call   13524 <alloc::raw_vec::handle_error>
   123a6:	jmp    1246f <native_feature_probe::main+0x19ef>
   123ab:	xor    %esi,%esi
   123ad:	jmp    123ec <native_feature_probe::main+0x196c>
   123af:	mov    $0x1,%sil
   123b2:	jmp    123ec <native_feature_probe::main+0x196c>
   123b4:	lea    0x3e20d(%rip),%rdx        # 505c8 <__frame_dummy_init_array_entry+0x1b8>
   123bb:	mov    $0x6,%edi
   123c0:	mov    %rbx,%rsi
   123c3:	mov    0x8(%rsp),%r12
   123c8:	mov    0x20(%rsp),%r13
   123cd:	call   14b13 <core::panicking::panic_bounds_check>
   123d2:	jmp    1246f <native_feature_probe::main+0x19ef>
   123d7:	mov    0x18(%rsp),%r14
   123dc:	mov    0x8(%rsp),%r12
   123e1:	mov    $0xa,%bpl
   123e4:	jmp    117bc <native_feature_probe::main+0xd3c>
   123e9:	mov    $0x2,%sil
   123ec:	mov    %sil,0x180(%rsp)
   123f4:	lea    -0x94b4(%rip),%rdi        # 8f47 <core::unicode::unicode_data::grapheme_extend::SHORT_OFFSET_RUNS+0x9fb>
   123fb:	lea    0x3e176(%rip),%rcx        # 50578 <__frame_dummy_init_array_entry+0x168>
   12402:	lea    0x3e047(%rip),%r8        # 50450 <__frame_dummy_init_array_entry+0x40>
   12409:	lea    0x180(%rsp),%rdx
   12411:	mov    $0x2b,%esi
   12416:	call   16780 <core::result::unwrap_failed>
   1241b:	jmp    1246f <native_feature_probe::main+0x19ef>
   1241d:	xor    %ebp,%ebp
   1241f:	mov    0x18(%rsp),%r14
   12424:	jmp    117c9 <native_feature_probe::main+0xd49>
   12429:	mov    $0x1,%bpl
   1242c:	mov    0x18(%rsp),%r14
   12431:	jmp    117c9 <native_feature_probe::main+0xd49>
   12436:	mov    $0x8,%edi
   1243b:	mov    %r15,%rsi
   1243e:	call   13524 <alloc::raw_vec::handle_error>
   12443:	mov    $0x4,%bpl
   12446:	jmp    117b7 <native_feature_probe::main+0xd37>
   1244b:	mov    %r10,0x68(%rsp)
   12450:	lea    0x3e1a1(%rip),%rdx        # 505f8 <__frame_dummy_init_array_entry+0x1e8>
   12457:	mov    0x68(%rsp),%rsi
   1245c:	call   14b13 <core::panicking::panic_bounds_check>
   12461:	jmp    1246f <native_feature_probe::main+0x19ef>
   12463:	lea    0x3e02e(%rip),%rdi        # 50498 <__frame_dummy_init_array_entry+0x88>
   1246a:	call   16960 <core::panicking::panic_const::panic_const_div_by_zero>
   1246f:	ud2
   12471:	mov    0x8(%rsp),%r12
   12476:	mov    $0xa,%bpl
   12479:	jmp    117b7 <native_feature_probe::main+0xd37>
   1247e:	mov    0x18(%rsp),%r14
   12483:	jmp    117c9 <native_feature_probe::main+0xd49>
   12488:	jmp    1248a <native_feature_probe::main+0x1a0a>
   1248a:	mov    %rax,%rbx
   1248d:	lea    0xc0(%rsp),%rdi
   12495:	call   107b0 <core::ptr::drop_glue::<native_feature_probe::codec::Names>>
   1249a:	mov    0x18(%rsp),%r14
   1249f:	mov    0x8(%rsp),%r12
   124a4:	jmp    125aa <native_feature_probe::main+0x1b2a>
   124a9:	jmp    12590 <native_feature_probe::main+0x1b10>
   124ae:	jmp    12536 <native_feature_probe::main+0x1ab6>
   124b3:	mov    %rax,%rbx
   124b6:	test   %r14,%r14
   124b9:	je     124dc <native_feature_probe::main+0x1a5c>
   124bb:	mov    %r15,%rdi
   124be:	jmp    124d6 <native_feature_probe::main+0x1a56>
   124c0:	mov    %rax,%rbx
   124c3:	cmpq   $0x0,0x180(%rsp)
   124cc:	je     124dc <native_feature_probe::main+0x1a5c>
   124ce:	mov    0x188(%rsp),%rdi
   124d6:	call   *0x3fcdc(%rip)        # 521b8 <free@GLIBC_2.2.5>
   124dc:	mov    0x18(%rsp),%r14
   124e1:	mov    0x8(%rsp),%r12
   124e6:	mov    0x20(%rsp),%r13
   124eb:	jmp    125c7 <native_feature_probe::main+0x1b47>
   124f0:	mov    %rax,%rbx
   124f3:	jmp    125d5 <native_feature_probe::main+0x1b55>
   124f8:	mov    %rax,%rbx
   124fb:	test   %r15,%r15
   124fe:	je     12521 <native_feature_probe::main+0x1aa1>
   12500:	mov    %r12,%rdi
   12503:	call   *0x3fcaf(%rip)        # 521b8 <free@GLIBC_2.2.5>
   12509:	lea    0x180(%rsp),%rdi
   12511:	call   4e350 <core::ptr::drop_glue::<alloc::vec::Vec<std::ffi::os_str::OsString>>>
   12516:	mov    %rbx,%rdi
   12519:	call   4f3f0 <_Unwind_Resume@plt>
   1251e:	mov    %rax,%rbx
   12521:	lea    0x180(%rsp),%rdi
   12529:	call   4e350 <core::ptr::drop_glue::<alloc::vec::Vec<std::ffi::os_str::OsString>>>
   1252e:	mov    %rbx,%rdi
   12531:	call   4f3f0 <_Unwind_Resume@plt>
   12536:	mov    %rax,%rbx
   12539:	mov    0x8(%rsp),%r12
   1253e:	mov    0x20(%rsp),%r13
   12543:	jmp    12593 <native_feature_probe::main+0x1b13>
   12545:	mov    %rax,%rbx
   12548:	lea    0x180(%rsp),%rdi
   12550:	call   10730 <core::ptr::drop_glue::<std::env::ArgsOs>>
   12555:	mov    %rbx,%rdi
   12558:	call   4f3f0 <_Unwind_Resume@plt>
   1255d:	mov    %rax,%rbx
   12560:	lea    0xc0(%rsp),%rdi
   12568:	call   10850 <core::ptr::drop_glue::<std::io::error::Error>>
   1256d:	mov    0x18(%rsp),%r14
   12572:	jmp    125c7 <native_feature_probe::main+0x1b47>
   12574:	call   16843 <core::panicking::panic_in_cleanup>
   12579:	mov    %rax,%rbx
   1257c:	lea    0xc0(%rsp),%rdi
   12584:	call   10850 <core::ptr::drop_glue::<std::io::error::Error>>
   12589:	jmp    125d5 <native_feature_probe::main+0x1b55>
   1258b:	call   16843 <core::panicking::panic_in_cleanup>
   12590:	mov    %rax,%rbx
   12593:	lea    0x180(%rsp),%rdi
   1259b:	call   107b0 <core::ptr::drop_glue::<native_feature_probe::codec::Names>>
   125a0:	mov    0x18(%rsp),%r14
   125a5:	jmp    125c7 <native_feature_probe::main+0x1b47>
   125a7:	mov    %rax,%rbx
   125aa:	mov    0x20(%rsp),%r13
   125af:	cmpq   $0x0,0x50(%rsp)
   125b5:	je     125c7 <native_feature_probe::main+0x1b47>
   125b7:	mov    0x28(%rsp),%rdi
   125bc:	call   *0x3fbf6(%rip)        # 521b8 <free@GLIBC_2.2.5>
   125c2:	jmp    125c7 <native_feature_probe::main+0x1b47>
   125c4:	mov    %rax,%rbx
   125c7:	test   %r13,%r13
   125ca:	je     125d5 <native_feature_probe::main+0x1b55>
   125cc:	mov    %r12,%rdi
   125cf:	call   *0x3fbe3(%rip)        # 521b8 <free@GLIBC_2.2.5>
   125d5:	cmpq   $0x0,0xb0(%rsp)
   125de:	jne    125e8 <native_feature_probe::main+0x1b68>
   125e0:	mov    %rbx,%rdi
   125e3:	call   4f3f0 <_Unwind_Resume@plt>
   125e8:	mov    %r14,%rdi
   125eb:	call   *0x3fbc7(%rip)        # 521b8 <free@GLIBC_2.2.5>
   125f1:	mov    %rbx,%rdi
   125f4:	call   4f3f0 <_Unwind_Resume@plt>
