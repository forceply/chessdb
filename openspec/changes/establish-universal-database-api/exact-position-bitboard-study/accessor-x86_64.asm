00000000001068f0 <exact_probe::direct_pawns>:
  1068f0:	48 89 f8             	mov    %rdi,%rax
  1068f3:	0f b6 c4             	movzbl %ah,%eax
  1068f6:	48 c1 ee 28          	shr    $0x28,%rsi
  1068fa:	81 e6 00 ff ff 00    	and    $0xffff00,%esi
  106900:	09 c6                	or     %eax,%esi
  106902:	66 c1 c6 08          	rol    $0x8,%si
  106906:	89 f0                	mov    %esi,%eax
  106908:	25 0f 0f 00 00       	and    $0xf0f,%eax
  10690d:	c1 e0 04             	shl    $0x4,%eax
  106910:	c1 ee 04             	shr    $0x4,%esi
  106913:	81 e6 0f 0f 00 00    	and    $0xf0f,%esi
  106919:	09 c6                	or     %eax,%esi
  10691b:	89 f0                	mov    %esi,%eax
  10691d:	25 33 33 00 00       	and    $0x3333,%eax
  106922:	c1 ee 02             	shr    $0x2,%esi
  106925:	81 e6 33 33 00 00    	and    $0x3333,%esi
  10692b:	8d 04 86             	lea    (%rsi,%rax,4),%eax
  10692e:	89 c1                	mov    %eax,%ecx
  106930:	81 e1 55 55 00 00    	and    $0x5555,%ecx
  106936:	d1 e8                	shr    $1,%eax
  106938:	25 55 55 00 00       	and    $0x5555,%eax
  10693d:	8d 04 48             	lea    (%rax,%rcx,2),%eax
  106940:	c3                   	ret
  106941:	cc                   	int3
  106942:	cc                   	int3
  106943:	cc                   	int3
0000000000106950 <exact_probe::selected_piece>:
  106950:	31 c0                	xor    %eax,%eax
  106952:	85 f6                	test   %esi,%esi
  106954:	b9 30 00 00 00       	mov    $0x30,%ecx
  106959:	0f 45 c8             	cmovne %eax,%ecx
  10695c:	48 01 f9             	add    %rdi,%rcx
  10695f:	0f b6 c2             	movzbl %dl,%eax
  106962:	48 8b 04 c1          	mov    (%rcx,%rax,8),%rax
  106966:	c3                   	ret
000000000010b4c0 <exact_probe::key_pawns>:
  10b4c0:	48 83 ec 68          	sub    $0x68,%rsp
  10b4c4:	48 89 fe             	mov    %rdi,%rsi
  10b4c7:	48 89 e7             	mov    %rsp,%rdi
  10b4ca:	ff 15 18 a3 04 00    	call   *0x4a318(%rip)        # 1557e8 <_DYNAMIC+0x310>
  10b4d0:	0f b6 44 24 01       	movzbl 0x1(%rsp),%eax
  10b4d5:	0f b6 4c 24 36       	movzbl 0x36(%rsp),%ecx
  10b4da:	c1 e1 08             	shl    $0x8,%ecx
  10b4dd:	09 c1                	or     %eax,%ecx
  10b4df:	66 c1 c1 08          	rol    $0x8,%cx
  10b4e3:	89 c8                	mov    %ecx,%eax
  10b4e5:	25 0f 0f 00 00       	and    $0xf0f,%eax
  10b4ea:	c1 e0 04             	shl    $0x4,%eax
  10b4ed:	c1 e9 04             	shr    $0x4,%ecx
  10b4f0:	81 e1 0f 0f 00 00    	and    $0xf0f,%ecx
  10b4f6:	09 c1                	or     %eax,%ecx
  10b4f8:	89 c8                	mov    %ecx,%eax
  10b4fa:	25 33 33 00 00       	and    $0x3333,%eax
  10b4ff:	c1 e9 02             	shr    $0x2,%ecx
  10b502:	81 e1 33 33 00 00    	and    $0x3333,%ecx
  10b508:	8d 04 81             	lea    (%rcx,%rax,4),%eax
  10b50b:	89 c1                	mov    %eax,%ecx
  10b50d:	81 e1 55 55 00 00    	and    $0x5555,%ecx
  10b513:	d1 e8                	shr    $1,%eax
  10b515:	25 55 55 00 00       	and    $0x5555,%eax
  10b51a:	8d 04 48             	lea    (%rax,%rcx,2),%eax
  10b51d:	48 83 c4 68          	add    $0x68,%rsp
