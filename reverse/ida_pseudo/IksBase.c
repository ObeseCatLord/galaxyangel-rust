
/* ===== ??0CIdxRead@@QAE@XZ ===== */
/* 62001000..62001026  38 B */
CIdxRead *__thiscall CIdxRead::CIdxRead(CIdxRead *this)
{
  *((_DWORD *)this + 1) = 0;
  *((_DWORD *)this + 2) = 0;
  *((_DWORD *)this + 3) = 0;
  *((_DWORD *)this + 4) = 0;
  *((_DWORD *)this + 5) = 0;
  *((_DWORD *)this + 6) = 0;
  *(_DWORD *)this = &CIdxRead::`vftable';
  InstallIPFProc();
  return this;
}

/* ===== sub_62001050 ===== */
/* 62001050..620010A4  84 B */
CIdxRead *__thiscall sub_62001050(CIdxRead *this, char a2)
{
  if ( (a2 & 2) != 0 )
  {
    `eh vector destructor iterator'(
      this,
      0x1Cu,
      *((_DWORD *)this - 1),
      (void (__thiscall *)(void *))CIdxRead::~CIdxRead);
    if ( (a2 & 1) != 0 )
      sub_6200DC70((char *)this - 4);
    return (CIdxRead *)((char *)this - 4);
  }
  else
  {
    CIdxRead::~CIdxRead(this);
    if ( (a2 & 1) != 0 )
      sub_6200DC70(this);
    return this;
  }
}

/* ===== ??0CIdxRead@@QAE@ABV0@@Z ===== */
/* 620010B0..62001299  489 B */
CIdxRead *__thiscall CIdxRead::CIdxRead(CIdxRead *this, const struct CIdxRead *a2)
{
  CIdxRead *v2; // ebx
  CMem *v3; // eax
  CMem *v4; // eax
  _BYTE *v5; // eax
  _DWORD *v6; // edi
  int v7; // esi
  int v8; // ecx
  int v9; // eax
  _DWORD *v10; // eax
  _DWORD *v11; // edx
  _DWORD *i; // ecx
  _BYTE *v13; // eax
  _DWORD *v14; // ebp
  int v15; // esi
  int v16; // eax
  int v17; // eax
  char *v18; // ebx
  char *v19; // edx
  char *j; // eax
  int v21; // eax

  v2 = this;
  *((_DWORD *)this + 1) = *((_DWORD *)a2 + 1);
  *((_DWORD *)this + 2) = *((_DWORD *)a2 + 2);
  *((_DWORD *)this + 3) = *((_DWORD *)a2 + 3);
  *((_DWORD *)this + 4) = 0;
  *((_DWORD *)this + 5) = 0;
  *((_DWORD *)this + 6) = 0;
  *(_DWORD *)this = &CIdxRead::`vftable';
  InstallIPFProc();
  if ( *((_DWORD *)a2 + 6) )
  {
    v3 = (CMem *)sub_6200DBE0(0x14u);
    if ( v3 )
      v4 = CMem::CMem(v3, *((const struct CMem **)a2 + 6));
    else
      v4 = 0;
    *((_DWORD *)v2 + 6) = v4;
  }
  if ( *((_DWORD *)a2 + 4) )
  {
    v5 = (_BYTE *)sub_6200DBE0(0x10u);
    v6 = v5;
    if ( v5 )
    {
      v7 = *((_DWORD *)a2 + 4);
      *v5 = *(_BYTE *)v7;
      v8 = *(_DWORD *)(v7 + 4);
      if ( v8 )
        v9 = (*(_DWORD *)(v7 + 8) - v8) >> 3;
      else
        v9 = 0;
      if ( v9 < 0 )
        v9 = 0;
      v10 = (_DWORD *)sub_6200DBE0(8 * v9);
      v6[1] = v10;
      v11 = *(_DWORD **)(v7 + 8);
      for ( i = *(_DWORD **)(v7 + 4); i != v11; v10 += 2 )
      {
        if ( v10 )
        {
          *v10 = *i;
          v10[1] = i[1];
        }
        i += 2;
      }
      v6[2] = v10;
      v6[3] = v10;
    }
    else
    {
      v6 = 0;
    }
    *((_DWORD *)v2 + 4) = v6;
  }
  if ( *((_DWORD *)a2 + 5) )
  {
    v13 = (_BYTE *)sub_6200DBE0(0x10u);
    v14 = v13;
    if ( v13 )
    {
      v15 = *((_DWORD *)a2 + 5);
      *v13 = *(_BYTE *)v15;
      v16 = *(_DWORD *)(v15 + 4);
      if ( v16 )
        v16 = (*(_DWORD *)(v15 + 8) - v16) / 24;
      if ( v16 < 0 )
        v16 = 0;
      v17 = sub_6200DBE0(24 * v16);
      v14[1] = v17;
      v18 = *(char **)(v15 + 8);
      v19 = (char *)v17;
      for ( j = *(char **)(v15 + 4); j != v18; v19 += 24 )
      {
        if ( v19 )
          qmemcpy(v19, j, 0x18u);
        j += 24;
      }
      v2 = this;
      v14[2] = v19;
      v14[3] = v19;
    }
    else
    {
      v14 = 0;
    }
    *((_DWORD *)v2 + 5) = v14;
  }
  if ( *((_DWORD *)v2 + 6) && *((_DWORD *)v2 + 4) && *((_DWORD *)v2 + 5) )
  {
    v21 = *((_DWORD *)v2 + 2);
    LOBYTE(v21) = v21 | 1;
  }
  else
  {
    v21 = *((_DWORD *)v2 + 2);
    LOBYTE(v21) = v21 & 0xFC;
  }
  *((_DWORD *)v2 + 2) = v21;
  return v2;
}

/* ===== ??4CIdxRead@@QAEAAV0@ABV0@@Z ===== */
/* 620012A0..620014D9  569 B */
_DWORD *__thiscall CIdxRead::operator=(_DWORD *this, int a2)
{
  int v2; // ebx
  _DWORD *v3; // edi
  void (__thiscall ***v4)(_DWORD, int); // ecx
  int v5; // esi
  void *v6; // esi
  CMem *v7; // eax
  CMem *v8; // eax
  int v9; // ebp
  int v10; // esi
  int v11; // ecx
  int v12; // eax
  int v13; // eax
  int v14; // ebx
  int v15; // esi
  int i; // edi
  _BYTE *v17; // eax
  _DWORD *v18; // ebp
  int v19; // esi
  int v20; // eax
  int v21; // edx
  int v22; // eax
  int v23; // eax
  int v24; // ebx
  int v25; // esi
  int j; // edi
  int v27; // eax

  v2 = a2;
  v3 = this;
  if ( this != (_DWORD *)a2 )
  {
    this[2] = *(_DWORD *)(a2 + 8);
    this[1] = *(_DWORD *)(a2 + 4);
    v4 = (void (__thiscall ***)(_DWORD, int))this[6];
    if ( v4 )
    {
      (**v4)(v4, 1);
      v3[6] = 0;
    }
    v5 = v3[4];
    if ( v5 )
    {
      nullsub_1(*(_DWORD *)(v5 + 4), *(_DWORD *)(v5 + 8));
      sub_6200DC70(*(LPVOID *)(v5 + 4));
      *(_DWORD *)(v5 + 4) = 0;
      *(_DWORD *)(v5 + 8) = 0;
      *(_DWORD *)(v5 + 12) = 0;
      sub_6200DC70((LPVOID)v5);
      v3[4] = 0;
    }
    v6 = (void *)v3[5];
    if ( v6 )
    {
      sub_62004AF0(v3[5]);
      sub_6200DC70(v6);
      v3[5] = 0;
    }
    if ( *(_DWORD *)(a2 + 24) )
    {
      v7 = (CMem *)sub_6200DBE0(0x14u);
      if ( v7 )
        v8 = CMem::CMem(v7, *(const struct CMem **)(a2 + 24));
      else
        v8 = 0;
      v3[6] = v8;
    }
    if ( *(_DWORD *)(a2 + 16) )
    {
      v9 = sub_6200DBE0(0x10u);
      if ( v9 )
      {
        v10 = *(_DWORD *)(a2 + 16);
        *(_BYTE *)v9 = *(_BYTE *)v10;
        v11 = *(_DWORD *)(v10 + 4);
        if ( v11 )
          v12 = (*(_DWORD *)(v10 + 8) - v11) >> 3;
        else
          v12 = 0;
        if ( v12 < 0 )
          v12 = 0;
        v13 = sub_6200DBE0(8 * v12);
        *(_DWORD *)(v9 + 4) = v13;
        v14 = *(_DWORD *)(v10 + 8);
        v15 = *(_DWORD *)(v10 + 4);
        for ( i = v13; v15 != v14; i += 8 )
        {
          sub_62004A70(i, v15);
          v15 += 8;
        }
        v2 = a2;
        *(_DWORD *)(v9 + 8) = i;
        *(_DWORD *)(v9 + 12) = i;
        v3 = this;
      }
      else
      {
        v9 = 0;
      }
      v3[4] = v9;
    }
    if ( *(_DWORD *)(v2 + 20) )
    {
      v17 = (_BYTE *)sub_6200DBE0(0x10u);
      v18 = v17;
      if ( v17 )
      {
        v19 = *(_DWORD *)(v2 + 20);
        *v17 = *(_BYTE *)v19;
        v20 = *(_DWORD *)(v19 + 4);
        if ( v20 )
          v21 = (*(_DWORD *)(v19 + 8) - v20) / 24;
        else
          v21 = 0;
        v22 = v21;
        if ( v21 < 0 )
          v22 = 0;
        v23 = sub_6200DBE0(24 * v22);
        v18[1] = v23;
        v24 = *(_DWORD *)(v19 + 8);
        v25 = *(_DWORD *)(v19 + 4);
        for ( j = v23; v25 != v24; j += 24 )
        {
          sub_62004A90(j, v25);
          v25 += 24;
        }
        v18[2] = j;
        v18[3] = j;
        v3 = this;
      }
      else
      {
        v18 = 0;
      }
      v3[5] = v18;
    }
    if ( v3[6] && v3[4] && v3[5] )
    {
      v27 = v3[2];
      LOBYTE(v27) = v27 | 1;
    }
    else
    {
      v27 = v3[2];
      LOBYTE(v27) = v27 & 0xFC;
    }
    v3[2] = v27;
  }
  return v3;
}

/* ===== ??1CIdxRead@@UAE@XZ ===== */
/* 620014E0..6200155A  122 B */
void __thiscall CIdxRead::~CIdxRead(CIdxRead *this)
{
  void (__thiscall ***v2)(_DWORD, int); // ecx
  int v3; // esi
  int v4; // esi

  *(_DWORD *)this = &CIdxRead::`vftable';
  UnInstallIPFProc();
  v2 = (void (__thiscall ***)(_DWORD, int))*((_DWORD *)this + 6);
  if ( v2 )
  {
    (**v2)(v2, 1);
    *((_DWORD *)this + 6) = 0;
  }
  v3 = *((_DWORD *)this + 4);
  if ( v3 )
  {
    sub_6200DC70(*(LPVOID *)(v3 + 4));
    *(_DWORD *)(v3 + 4) = 0;
    *(_DWORD *)(v3 + 8) = 0;
    *(_DWORD *)(v3 + 12) = 0;
    sub_6200DC70((LPVOID)v3);
    *((_DWORD *)this + 4) = 0;
  }
  v4 = *((_DWORD *)this + 5);
  if ( v4 )
  {
    sub_6200DC70(*(LPVOID *)(v4 + 4));
    *(_DWORD *)(v4 + 4) = 0;
    *(_DWORD *)(v4 + 8) = 0;
    *(_DWORD *)(v4 + 12) = 0;
    sub_6200DC70((LPVOID)v4);
    *((_DWORD *)this + 5) = 0;
  }
}

/* ===== ?Open@CIdxRead@@QAEHPBD@Z ===== */
/* 62001560..62001E6B  2315 B */
int __thiscall CIdxRead::Open(CIdxRead *this, CHAR *pszFileName)
{
  int v3; // ebx
  unsigned int v4; // eax
  const CHAR *v5; // esi
  int v6; // esi
  _BYTE *v8; // eax
  _BYTE *v9; // ebp
  _BYTE *v10; // edi
  _BYTE *v11; // esi
  unsigned int v12; // eax
  int v13; // ecx
  int v14; // edx
  LPSTR v15; // eax
  int v16; // esi
  _BYTE *v17; // edi
  int v18; // eax
  CMem *v19; // eax
  CMem *v20; // eax
  CIdxRead *v21; // edi
  const void *v22; // esi
  unsigned int v23; // ebp
  void *v24; // eax
  int v25; // eax
  char v26; // cl
  int *v27; // esi
  CIdxRead *v28; // ebp
  int v29; // ecx
  int v30; // ebx
  unsigned int v31; // eax
  int v32; // eax
  int v33; // edi
  int v34; // eax
  int v35; // esi
  _DWORD *v36; // edi
  int v37; // eax
  int v38; // eax
  char v39; // dl
  int *v40; // esi
  int v41; // eax
  int v42; // ebx
  unsigned int v43; // edx
  int v44; // eax
  int v45; // eax
  int v46; // edi
  int v47; // ebx
  int v48; // ebp
  int v49; // eax
  _DWORD *v50; // ecx
  int v51; // esi
  _DWORD *v52; // edi
  int v53; // eax
  int v54; // ecx
  int *v55; // eax
  int v56; // eax
  int v57; // edx
  int v58; // ebp
  _DWORD *v59; // eax
  _DWORD *v60; // esi
  _DWORD *v61; // eax
  void *v62; // esi
  void *v63; // eax
  _DWORD *v64; // ecx
  _DWORD *v65; // edi
  _DWORD *v66; // esi
  void *v67; // esi
  int v68; // [esp-Ch] [ebp-2E8h]
  int v69; // [esp-8h] [ebp-2E4h]
  int v70; // [esp-4h] [ebp-2E0h]
  int v71; // [esp+10h] [ebp-2CCh] BYREF
  int i; // [esp+14h] [ebp-2C8h] BYREF
  char v73; // [esp+1Bh] [ebp-2C1h] BYREF
  CIdxRead *v74; // [esp+1Ch] [ebp-2C0h] BYREF
  char v75[4]; // [esp+20h] [ebp-2BCh] BYREF
  _DWORD *v76; // [esp+24h] [ebp-2B8h]
  int v77; // [esp+2Ch] [ebp-2B0h]
  char v78[4]; // [esp+30h] [ebp-2ACh] BYREF
  _DWORD *v79; // [esp+34h] [ebp-2A8h]
  int v80; // [esp+3Ch] [ebp-2A0h]
  _BYTE *v81; // [esp+40h] [ebp-29Ch] BYREF
  _BYTE *v82; // [esp+44h] [ebp-298h]
  char v83; // [esp+49h] [ebp-293h] BYREF
  char v84; // [esp+4Ah] [ebp-292h] BYREF
  char v85; // [esp+4Bh] [ebp-291h] BYREF
  int v86; // [esp+4Ch] [ebp-290h] BYREF
  unsigned int v87; // [esp+50h] [ebp-28Ch]
  LPARAM lParam1[3]; // [esp+54h] [ebp-288h] BYREF
  LPCSTR v89; // [esp+60h] [ebp-27Ch]
  unsigned int v90; // [esp+64h] [ebp-278h]
  int v91; // [esp+68h] [ebp-274h] BYREF
  unsigned int v92; // [esp+6Ch] [ebp-270h]
  int v93; // [esp+70h] [ebp-26Ch]
  _BYTE *v94; // [esp+74h] [ebp-268h]
  _BYTE *v95; // [esp+78h] [ebp-264h]
  int v96; // [esp+7Ch] [ebp-260h]
  int v97[7]; // [esp+80h] [ebp-25Ch] BYREF
  _BYTE v98[20]; // [esp+9Ch] [ebp-240h] BYREF
  _DWORD v99[2]; // [esp+B0h] [ebp-22Ch] BYREF
  _BYTE v100[8]; // [esp+B8h] [ebp-224h] BYREF
  char v101[8]; // [esp+C0h] [ebp-21Ch] BYREF
  char String[260]; // [esp+C8h] [ebp-214h] BYREF
  CHAR String1[260]; // [esp+1CCh] [ebp-110h] BYREF
  int v104; // [esp+2D8h] [ebp-4h]

  v74 = this;
  CIdxRead::Close(this);
  CMem::CMem((CMem *)lParam1);
  v3 = 0;
  v104 = 0;
  v4 = LoadToCMem(pszFileName, (LPARAM)lParam1);
  if ( v4 )
  {
    *((_DWORD *)this + 1) = v4 | 0x1100D00;
LABEL_48:
    v104 = -1;
    CMem::~CMem((CMem *)lParam1);
    return 0;
  }
  v5 = v89;
  if ( *(_DWORD *)v89 == 1480870217 )
  {
    v6 = CIdxRead::OpenFinalized(this, (const struct CMem *)lParam1);
    v104 = -1;
    CMem::~CMem((CMem *)lParam1);
    return v6;
  }
  i = (int)&v89[v90];
  CMem::CMem((CMem *)v98);
  LOBYTE(v104) = 1;
  v8 = CMem::Alloc((CMem *)v98, v90);
  v82 = v8;
  if ( !v8 )
  {
    *((_DWORD *)this + 1) = 823135493;
    LOBYTE(v104) = 0;
    CMem::~CMem((CMem *)v98);
    v104 = -1;
    CMem::~CMem((CMem *)lParam1);
    return 0;
  }
  v9 = v8;
  memset(v97, 0, sizeof(v97));
  v71 = 0;
  sub_62003190(&v85, 0, &v84);
  LOBYTE(v104) = 2;
  sub_62003590(&v73, 0, &v83);
  LOBYTE(v104) = 3;
  if ( v5 )
  {
    do
    {
      sub_62001EB0(v5, i, (int)v97);
      if ( v97[0] )
      {
        v10 = (_BYTE *)sub_620020A0(v9, v97[0], v97[1]);
        v11 = (_BYTE *)(v9 - v82);
        v12 = 0;
        v13 = 0;
        while ( *v9 )
        {
          v14 = (char)*v9;
          v13 += v14;
          v12 = v14 + (v12 << 8);
          ++v9;
          if ( (v12 & 0xFF800000) != 0 )
            v12 %= 0xFFF9D7u;
        }
        v3 = (v13 << 24) | v12;
        v99[0] = v3;
        v71 = v3;
        v99[1] = v11;
        sub_62003260(v101, v99);
        v9 = v10;
      }
      else if ( v97[2] )
      {
        v70 = v97[3];
        if ( *(_BYTE *)v97[2] == 35 )
        {
          v15 = CharNextExA(0, (LPCSTR)v97[2], 0);
          sub_620020A0(String, v15, v70);
          v16 = atol(String);
          v17 = 0;
          v87 = v16 & 0x7FFFFFFF;
        }
        else
        {
          v81 = (_BYTE *)sub_620020A0(v9, v97[2], v97[3]);
          v16 = -1;
          v17 = (_BYTE *)(v9 - v82);
          v18 = sub_62001E70(v9);
          v9 = v81;
          v87 = v18 | 0x80000000;
        }
        v81 = (_BYTE *)sub_620020A0(v9, v97[4], v97[5]);
        v95 = (_BYTE *)(v9 - v82);
        v96 = v81 - v9;
        v91 = v3;
        v92 = v87;
        v93 = v16;
        v94 = v17;
        sub_620035D0(v100, &v91);
        if ( !v100[4] )
          lstrcpynA(String1, (LPCSTR)v97[2], v97[3] - v97[2] + 1);
        v9 = v81;
        v3 = v71;
      }
      v5 = (const CHAR *)v97[6];
    }
    while ( v97[6] );
  }
  v19 = (CMem *)sub_6200DBE0(0x14u);
  i = (int)v19;
  LOBYTE(v104) = 4;
  if ( v19 )
    v20 = CMem::CMem(v19);
  else
    v20 = 0;
  v21 = v74;
  LOBYTE(v104) = 3;
  *((_DWORD *)v74 + 6) = v20;
  if ( !v20 )
  {
    *((_DWORD *)v21 + 1) = 823135494;
    LOBYTE(v104) = 2;
    sub_62002A80(v75);
    LOBYTE(v104) = 1;
    sub_620029A0(v78);
    LOBYTE(v104) = 0;
    CMem::~CMem((CMem *)v98);
    v104 = -1;
    CMem::~CMem((CMem *)lParam1);
    return 0;
  }
  v22 = v82;
  v23 = v9 - v82;
  v24 = CMem::Alloc(v20, v23);
  if ( !v24 )
  {
    *((_DWORD *)v21 + 1) = 823135495;
    LOBYTE(v104) = 2;
    sub_62002A80(v75);
    LOBYTE(v104) = 1;
    sub_620029A0(v78);
    LOBYTE(v104) = 0;
    CMem::~CMem((CMem *)v98);
    v104 = -1;
    CMem::~CMem((CMem *)lParam1);
    return 0;
  }
  qmemcpy(v24, v22, v23);
  v25 = sub_6200DBE0(0x10u);
  if ( v25 )
  {
    v26 = v73;
    *(_DWORD *)(v25 + 4) = 0;
    *(_BYTE *)v25 = v26;
    *(_DWORD *)(v25 + 8) = 0;
    *(_DWORD *)(v25 + 12) = 0;
    v27 = (int *)v25;
  }
  else
  {
    v27 = 0;
  }
  v28 = v74;
  *((_DWORD *)v74 + 4) = v27;
  if ( !v27 )
  {
    *((_DWORD *)v28 + 1) = 823135496;
    LOBYTE(v104) = 2;
    sub_62002A80(v75);
    LOBYTE(v104) = 1;
    sub_620029A0(v78);
    LOBYTE(v104) = 0;
    CMem::~CMem((CMem *)v98);
    v104 = -1;
    CMem::~CMem((CMem *)lParam1);
    return 0;
  }
  v29 = v27[1];
  v30 = v80;
  if ( v29 )
    v31 = (v27[3] - v29) >> 3;
  else
    v31 = 0;
  if ( v31 < v80 )
  {
    v32 = v80;
    if ( v80 < 0 )
      v32 = 0;
    v33 = sub_6200DBE0(8 * v32);
    sub_62002DC0(v27[1], v27[2], v33);
    i = v27[1];
    sub_6200DC70((LPVOID)i);
    v27[3] = v33 + 8 * v30;
    v34 = sub_62002980(v27);
    v27[1] = v33;
    v27[2] = v33 + 8 * v34;
  }
  v35 = *((_DWORD *)v28 + 4);
  v36 = v79;
  v37 = *v79;
  v71 = *v79;
  if ( (_DWORD *)v71 != v79 )
  {
    do
    {
      v86 = *(_DWORD *)(v37 + 12);
      v69 = *(_DWORD *)(v35 + 8);
      v87 = *(_DWORD *)(v37 + 16);
      sub_62004B20(v69, &v86);
      sub_620049D0(&v71);
      v37 = v71;
    }
    while ( (_DWORD *)v71 != v36 );
  }
  v38 = sub_6200DBE0(0x10u);
  if ( v38 )
  {
    v39 = v73;
    *(_DWORD *)(v38 + 4) = 0;
    *(_BYTE *)v38 = v39;
    *(_DWORD *)(v38 + 8) = 0;
    *(_DWORD *)(v38 + 12) = 0;
    v40 = (int *)v38;
  }
  else
  {
    v40 = 0;
  }
  *((_DWORD *)v28 + 5) = v40;
  if ( !v40 )
  {
    *((_DWORD *)v28 + 1) = 823135497;
    LOBYTE(v104) = 2;
    sub_62002A80(v75);
    LOBYTE(v104) = 1;
    sub_620029A0(v78);
    LOBYTE(v104) = 0;
    CMem::~CMem((CMem *)v98);
    goto LABEL_48;
  }
  v41 = v40[1];
  v42 = v77;
  v71 = v77;
  if ( v41 )
    v43 = (v40[3] - v41) / 24;
  else
    v43 = 0;
  if ( v43 < v77 )
  {
    v44 = v77;
    if ( v77 < 0 )
      v44 = 0;
    v45 = sub_6200DBE0(24 * v44);
    v46 = v40[1];
    v47 = v45;
    v48 = v45;
    for ( i = v40[2]; v46 != i; v48 += 24 )
    {
      sub_62004A90(v48, v46);
      v46 += 24;
    }
    i = v40[1];
    sub_6200DC70((LPVOID)i);
    v40[3] = v47 + 24 * v71;
    v49 = sub_62002E00(v40);
    v28 = v74;
    v40[1] = v47;
    v40[2] = v47 + 24 * v49;
    v42 = v77;
  }
  v50 = v76;
  v51 = *((_DWORD *)v28 + 5);
  v52 = v76;
  v53 = *v76;
  v71 = *v76;
  if ( (_DWORD *)v71 != v76 )
  {
    do
    {
      v54 = *(_DWORD *)(v53 + 16);
      v55 = (int *)(v53 + 24);
      v91 = v54;
      v92 = *(v55 - 1);
      v93 = *v55;
      v94 = (_BYTE *)v55[1];
      v95 = (_BYTE *)v55[2];
      v68 = *(_DWORD *)(v51 + 8);
      v96 = v55[3];
      sub_62004CD0(v68, 1, &v91);
      sub_62004A20(&v71);
      v53 = v71;
    }
    while ( (_DWORD *)v71 != v52 );
    v50 = v76;
    v42 = v77;
  }
  v56 = *((_DWORD *)v28 + 4);
  *((_DWORD *)v28 + 2) |= 1u;
  *((_DWORD *)v28 + 1) = 0;
  v57 = *(_DWORD *)(v56 + 4);
  if ( v57 )
    v58 = (*(_DWORD *)(v56 + 8) - v57) >> 3;
  else
    v58 = 0;
  v59 = (_DWORD *)*v50;
  LOBYTE(v104) = 2;
  v60 = v50;
  v71 = (int)v59;
  if ( v42 )
  {
    sub_62004390(v50[1]);
    v76[1] = dword_620305EC;
    v77 = 0;
    *v76 = v76;
    v76[2] = v76;
    sub_620035C0(&i);
  }
  else
  {
    if ( v59 == v50 )
      goto LABEL_69;
    do
    {
      v61 = (_DWORD *)sub_620046F0(&v74, 0);
      sub_62003F90(&v81, *v61);
    }
    while ( (_DWORD *)v71 != v60 );
  }
  v50 = v76;
LABEL_69:
  sub_6200DC70(v50);
  v76 = 0;
  v77 = 0;
  v62 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&i);
  if ( !--dword_620305E8 )
  {
    v62 = (void *)dword_620305EC;
    dword_620305EC = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&i);
  if ( v62 )
    sub_6200DC70(v62);
  v63 = v79;
  LOBYTE(v104) = 1;
  v64 = (_DWORD *)*v79;
  v65 = v79;
  v71 = *v79;
  if ( v80 )
  {
    sub_62003C40(v79[1]);
    v79[1] = dword_620305E4;
    v80 = 0;
    *v79 = v79;
    v79[2] = v79;
    sub_620031F0(&i);
LABEL_77:
    v63 = v79;
    goto LABEL_78;
  }
  if ( v64 != v79 )
  {
    do
    {
      v66 = v64;
      sub_620049D0(&v71);
      sub_62003840(&v74, v66);
      v64 = (_DWORD *)v71;
    }
    while ( (_DWORD *)v71 != v65 );
    goto LABEL_77;
  }
LABEL_78:
  sub_6200DC70(v63);
  v79 = 0;
  v80 = 0;
  v67 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&i);
  if ( !--dword_620305E0 )
  {
    v67 = (void *)dword_620305E4;
    dword_620305E4 = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&i);
  if ( v67 )
    sub_6200DC70(v67);
  LOBYTE(v104) = 0;
  CMem::~CMem((CMem *)v98);
  v104 = -1;
  CMem::~CMem((CMem *)lParam1);
  return v58;
}

/* ===== sub_62001E70 ===== */
/* 62001E70..62001EAE  62 B */
int __cdecl sub_62001E70(char *a1)
{
  char *v1; // ecx
  unsigned int v2; // edx
  int v3; // esi
  char i; // al

  v1 = a1;
  v2 = 0;
  v3 = 0;
  for ( i = *a1; *v1; i = *v1 )
  {
    v3 += i;
    v2 = i + (v2 << 8);
    ++v1;
    if ( (v2 & 0xFF800000) != 0 )
      v2 %= 0xFFF9D7u;
  }
  return v2 | (v3 << 24);
}

/* ===== sub_62001EB0 ===== */
/* 62001EB0..62001FD1  289 B */
const CHAR *__cdecl sub_62001EB0(LPCSTR lpCurrentChar, const CHAR *a2, const CHAR **a3)
{
  const CHAR *v3; // esi
  const CHAR *v4; // eax
  const CHAR *v5; // edi
  const CHAR *result; // eax
  int v7; // edi

  v3 = lpCurrentChar;
  memset(a3, 0, 0x1Cu);
  v4 = (const CHAR *)sub_62002010(lpCurrentChar, (int)a2);
  v5 = v4;
  if ( v4 == a2 )
    result = 0;
  else
    result = (const CHAR *)sub_62002060(v4, (int)a2);
  a3[6] = result;
  if ( v5 != lpCurrentChar )
  {
    if ( *lpCurrentChar == 91 )
    {
      result = CharNextExA(0, lpCurrentChar, 0);
      *a3 = result;
      if ( result >= v5 )
      {
LABEL_9:
        *a3 = 0;
      }
      else
      {
        while ( *result != 93 )
        {
          result = CharNextExA(0, result, 0);
          if ( result >= v5 )
            goto LABEL_9;
        }
        a3[1] = result;
      }
    }
    else
    {
      a3[2] = lpCurrentChar;
      if ( lpCurrentChar <= v5 )
      {
        while ( *v3 != 61 && !(unsigned __int8)sub_62001FE0(*v3) )
        {
          v3 = CharNextExA(0, v3, 0);
          if ( v3 > v5 )
            goto LABEL_17;
        }
        a3[3] = v3;
      }
LABEL_17:
      result = a3[3];
      if ( !result )
      {
        a3[2] = 0;
        return result;
      }
      if ( *v3 != 61 )
      {
        v7 = (int)a3[6];
        if ( !v7 )
          v7 = (int)a2;
        result = CharNextExA(0, v3, 0);
        v3 = result;
        if ( result == (const CHAR *)v7 )
        {
LABEL_25:
          a3[2] = 0;
          return result;
        }
        while ( *v3 != 61 )
        {
          result = CharNextExA(0, v3, 0);
          v3 = result;
          if ( result == (const CHAR *)v7 )
            goto LABEL_25;
        }
        v5 = (const CHAR *)sub_62002010(v3, (int)a2);
      }
      result = CharNextExA(0, v3, 0);
      a3[4] = result;
      a3[5] = v5;
    }
  }
  return result;
}

/* ===== sub_62001FE0 ===== */
/* 62001FE0..6200200F  47 B */
bool __cdecl sub_62001FE0(char a1)
{
  return a1 > 0 && a1 != 127 && (dword_62026234[a1 >> 5] & (1 << (a1 & 0x1F))) != 0;
}

/* ===== sub_62002010 ===== */
/* 62002010..62002052  66 B */
const CHAR *__cdecl sub_62002010(char *lpCurrentChar, unsigned int a2)
{
  const CHAR *v2; // esi
  char *v3; // eax

  v2 = lpCurrentChar;
  if ( !sub_62001FE0(*lpCurrentChar) )
  {
    do
    {
      v3 = CharNextExA(0, v2, 0);
      v2 = v3;
    }
    while ( (unsigned int)v3 < a2 && !sub_62001FE0(*v3) );
  }
  return v2;
}

/* ===== sub_62002060 ===== */
/* 62002060..620020A0  64 B */
unsigned int __cdecl sub_62002060(LPCSTR lpCurrentChar, const CHAR *a2)
{
  const CHAR *v2; // eax
  LPSTR v3; // eax

  v2 = lpCurrentChar;
  if ( *lpCurrentChar == 10 )
  {
LABEL_4:
    v3 = CharNextExA(0, v2, 0);
    return a2 != v3 ? (unsigned int)v3 : 0;
  }
  else
  {
    while ( 1 )
    {
      v2 = CharNextExA(0, v2, 0);
      if ( v2 == a2 )
        return 0;
      if ( *v2 == 10 )
        goto LABEL_4;
    }
  }
}

/* ===== sub_620020A0 ===== */
/* 620020A0..620020CF  47 B */
int __cdecl sub_620020A0(void *a1, const void *a2, int a3)
{
  qmemcpy(a1, a2, a3 - (_DWORD)a2);
  *((_BYTE *)a1 + a3 - (_DWORD)a2) = 0;
  return (int)a1 + a3 - (_DWORD)a2 + 1;
}

/* ===== sub_620020D0 ===== */
/* 620020D0..620021BA  234 B */
void __thiscall sub_620020D0(int this)
{
  _DWORD *v2; // edi
  int v3; // ecx
  _DWORD *v4; // eax
  void *i; // ebx
  int v6; // eax
  _DWORD *v7; // edi
  _DWORD *v8; // eax
  _DWORD *v9; // ebx
  void *v10; // esi
  _DWORD *v11; // [esp+10h] [ebp-Ch] BYREF
  char v12[4]; // [esp+14h] [ebp-8h] BYREF
  char v13[4]; // [esp+18h] [ebp-4h] BYREF

  v2 = *(_DWORD **)(this + 4);
  v3 = *(_DWORD *)(this + 12);
  v4 = (_DWORD *)*v2;
  v11 = (_DWORD *)*v2;
  if ( v3 )
  {
    v6 = dword_620305E4;
    v7 = (_DWORD *)v2[1];
    for ( i = v7; v7 != (_DWORD *)dword_620305E4; i = v7 )
    {
      sub_62003C40(v7[2]);
      v7 = (_DWORD *)*v7;
      sub_6200DC70(i);
      v6 = dword_620305E4;
    }
    *(_DWORD *)(*(_DWORD *)(this + 4) + 4) = v6;
    v8 = *(_DWORD **)(this + 4);
    *(_DWORD *)(this + 12) = 0;
    *v8 = v8;
    *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = *(_DWORD *)(this + 4);
    sub_620031F0(v12);
  }
  else if ( v4 != v2 )
  {
    do
    {
      v9 = v4;
      sub_620049D0(&v11);
      sub_62003840(v13, v9);
      v4 = v11;
    }
    while ( v11 != v2 );
  }
  sub_6200DC70(*(LPVOID *)(this + 4));
  *(_DWORD *)(this + 4) = 0;
  *(_DWORD *)(this + 12) = 0;
  v10 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&v11);
  if ( !--dword_620305E0 )
  {
    v10 = (void *)dword_620305E4;
    dword_620305E4 = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&v11);
  if ( v10 )
    sub_6200DC70(v10);
}

/* ===== sub_620021C0 ===== */
/* 620021C0..620022AA  234 B */
void __thiscall sub_620021C0(int this)
{
  _DWORD *v2; // edi
  int v3; // ecx
  _DWORD *v4; // eax
  void *i; // ebx
  int v6; // eax
  _DWORD *v7; // edi
  _DWORD *v8; // eax
  _DWORD *v9; // ebx
  void *v10; // esi
  _DWORD *v11; // [esp+10h] [ebp-Ch] BYREF
  char v12[4]; // [esp+14h] [ebp-8h] BYREF
  char v13[4]; // [esp+18h] [ebp-4h] BYREF

  v2 = *(_DWORD **)(this + 4);
  v3 = *(_DWORD *)(this + 12);
  v4 = (_DWORD *)*v2;
  v11 = (_DWORD *)*v2;
  if ( v3 )
  {
    v6 = dword_620305EC;
    v7 = (_DWORD *)v2[1];
    for ( i = v7; v7 != (_DWORD *)dword_620305EC; i = v7 )
    {
      sub_62004390(v7[2]);
      v7 = (_DWORD *)*v7;
      sub_6200DC70(i);
      v6 = dword_620305EC;
    }
    *(_DWORD *)(*(_DWORD *)(this + 4) + 4) = v6;
    v8 = *(_DWORD **)(this + 4);
    *(_DWORD *)(this + 12) = 0;
    *v8 = v8;
    *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = *(_DWORD *)(this + 4);
    sub_620035C0(v12);
  }
  else if ( v4 != v2 )
  {
    do
    {
      v9 = v4;
      sub_62004A20(&v11);
      sub_62003F90(v13, v9);
      v4 = v11;
    }
    while ( v11 != v2 );
  }
  sub_6200DC70(*(LPVOID *)(this + 4));
  *(_DWORD *)(this + 4) = 0;
  *(_DWORD *)(this + 12) = 0;
  v10 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&v11);
  if ( !--dword_620305E8 )
  {
    v10 = (void *)dword_620305EC;
    dword_620305EC = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&v11);
  if ( v10 )
    sub_6200DC70(v10);
}

/* ===== ?OpenFinalized@CIdxRead@@IAEHABVCMem@@@Z ===== */
/* 620022B0..6200243E  398 B */
int __thiscall CIdxRead::OpenFinalized(CIdxRead *this, const struct CMem *a2)
{
  int v2; // edi
  int v4; // ebp
  int v5; // edi
  int v6; // esi
  int v7; // ebp
  int v8; // eax
  int v9; // esi
  int v10; // eax
  CMem *v11; // eax
  CMem *v12; // eax
  unsigned int v13; // edi
  void *v14; // eax
  int v15; // ecx
  int v16; // ebx
  int v17; // ecx
  const struct CMem *v19; // [esp+24h] [ebp+4h]

  v2 = *((_DWORD *)a2 + 3);
  v4 = *(_DWORD *)(v2 + 4);
  v5 = v2 + 8;
  v6 = sub_6200DBE0(0x10u);
  if ( v6 )
  {
    *(_BYTE *)v6 = v6;
    *(_DWORD *)(v6 + 4) = 0;
    *(_DWORD *)(v6 + 8) = 0;
    *(_DWORD *)(v6 + 12) = 0;
    sub_62002B60(0, v5, v5 + 8 * v4);
  }
  else
  {
    v6 = 0;
  }
  *((_DWORD *)this + 4) = v6;
  if ( !v6 )
    *((_DWORD *)this + 1) = 823137793;
  v19 = *(const struct CMem **)(v5 + 8 * v4);
  v7 = v5 + 8 * v4 + 4;
  v8 = sub_6200DBE0(0x10u);
  v9 = v8;
  if ( v8 )
  {
    *(_BYTE *)v8 = (_BYTE)v19;
    *(_DWORD *)(v8 + 4) = 0;
    *(_DWORD *)(v8 + 8) = 0;
    *(_DWORD *)(v8 + 12) = 0;
    sub_62002E30(0, v7, v7 + 24 * (_DWORD)v19);
    v10 = v9;
  }
  else
  {
    v10 = 0;
  }
  *((_DWORD *)this + 5) = v10;
  if ( !v10 )
    *((_DWORD *)this + 1) = 823137794;
  v11 = (CMem *)sub_6200DBE0(0x14u);
  if ( v11 )
    v12 = CMem::CMem(v11);
  else
    v12 = 0;
  *((_DWORD *)this + 6) = v12;
  if ( !v12 )
    *((_DWORD *)this + 1) = 823137795;
  v13 = *(_DWORD *)(v7 + 24 * (_DWORD)v19);
  v14 = CMem::Alloc(v12, v13);
  if ( v14 )
  {
    qmemcpy(v14, (const void *)(v7 + 24 * (_DWORD)v19 + 4), v13);
    v15 = *((_DWORD *)this + 2);
    *((_DWORD *)this + 1) = 0;
    *((_DWORD *)this + 2) = v15 | 1;
    v16 = *((_DWORD *)this + 4);
    v17 = *(_DWORD *)(v16 + 4);
    if ( v17 )
      return (*(_DWORD *)(v16 + 8) - v17) >> 3;
  }
  else
  {
    *((_DWORD *)this + 1) = 823137796;
  }
  return 0;
}

/* ===== ?Close@CIdxRead@@QAEXXZ ===== */
/* 62002440..620024C3  131 B */
void __thiscall CIdxRead::Close(CIdxRead *this)
{
  void (__thiscall ***v2)(_DWORD, int); // ecx
  int v3; // esi
  int v4; // esi
  int v5; // eax

  if ( (*((_BYTE *)this + 8) & 1) != 0 )
  {
    v2 = (void (__thiscall ***)(_DWORD, int))*((_DWORD *)this + 6);
    if ( v2 )
    {
      (**v2)(v2, 1);
      *((_DWORD *)this + 6) = 0;
    }
    v3 = *((_DWORD *)this + 4);
    if ( v3 )
    {
      sub_6200DC70(*(LPVOID *)(v3 + 4));
      *(_DWORD *)(v3 + 4) = 0;
      *(_DWORD *)(v3 + 8) = 0;
      *(_DWORD *)(v3 + 12) = 0;
      sub_6200DC70((LPVOID)v3);
      *((_DWORD *)this + 4) = 0;
    }
    v4 = *((_DWORD *)this + 5);
    if ( v4 )
    {
      sub_6200DC70(*(LPVOID *)(v4 + 4));
      *(_DWORD *)(v4 + 4) = 0;
      *(_DWORD *)(v4 + 8) = 0;
      *(_DWORD *)(v4 + 12) = 0;
      sub_6200DC70((LPVOID)v4);
      *((_DWORD *)this + 5) = 0;
    }
  }
  v5 = *((_DWORD *)this + 2);
  *((_DWORD *)this + 3) = 0;
  LOBYTE(v5) = v5 & 0xFC;
  *((_DWORD *)this + 1) = 0;
  *((_DWORD *)this + 2) = v5;
}

/* ===== ?OpenSection@CIdxRead@@QBEHPBD@Z ===== */
/* 620024D0..620025BF  239 B */
int __thiscall CIdxRead::OpenSection(CIdxRead *this, const char *a2)
{
  const char *v4; // esi
  unsigned int v5; // eax
  int v6; // ecx
  int v7; // edx
  _DWORD *v8; // eax
  int v9; // eax
  _DWORD v10[2]; // [esp+8h] [ebp-10h] BYREF
  _DWORD v11[2]; // [esp+10h] [ebp-8h] BYREF

  if ( (*((_BYTE *)this + 8) & 1) != 0 )
  {
    v4 = a2;
    if ( a2 && *a2 )
    {
      v5 = 0;
      v6 = 0;
      do
      {
        v7 = *v4;
        v6 += v7;
        v5 = v7 + (v5 << 8);
        ++v4;
        if ( (v5 & 0xFF800000) != 0 )
          v5 %= 0xFFF9D7u;
      }
      while ( *v4 );
      v10[0] = v5 | (v6 << 24);
      v10[1] = a2;
      sub_62005000(v11, *(_DWORD *)(*((_DWORD *)this + 4) + 4), *(_DWORD *)(*((_DWORD *)this + 4) + 8), v10);
      v8 = (_DWORD *)v11[0];
      if ( v11[0] == v11[1] )
      {
        v9 = *((_DWORD *)this + 2);
        *((_DWORD *)this + 1) = -250606077;
        LOBYTE(v9) = v9 & 0xFD;
        *((_DWORD *)this + 3) = 0;
        *((_DWORD *)this + 2) = v9;
        return 0;
      }
      else
      {
        *((_DWORD *)this + 2) |= 2u;
        *((_DWORD *)this + 3) = *v8;
        *((_DWORD *)this + 1) = 0;
        return 1;
      }
    }
    else
    {
      *((_DWORD *)this + 1) = -250606078;
      return 0;
    }
  }
  else
  {
    *((_DWORD *)this + 1) = -250606079;
    return 0;
  }
}

/* ===== ?impl_GetStrFromIdx@CIdxRead@@IBEPBDHPAK@Z ===== */
/* 620025C0..620026A6  230 B */
const char *__thiscall CIdxRead::impl_GetStrFromIdx(CIdxRead *this, int a2, unsigned int *a3)
{
  char v4; // al
  int v6; // ecx
  int v7; // eax
  int v8; // ecx
  int v9; // eax
  _DWORD v10[2]; // [esp+4h] [ebp-38h] BYREF
  _DWORD v11[2]; // [esp+Ch] [ebp-30h] BYREF
  _DWORD v12[4]; // [esp+14h] [ebp-28h] BYREF
  _DWORD v13[6]; // [esp+24h] [ebp-18h] BYREF

  v4 = *((_BYTE *)this + 8);
  *((_DWORD *)this + 1) = 0;
  if ( (v4 & 2) != 0 )
  {
    v6 = *((_DWORD *)this + 3);
    v13[1] = a2 & 0x7FFFFFFF;
    v13[0] = v6;
    v13[2] = v12[0];
    v13[3] = v12[1];
    v13[5] = v12[3];
    v7 = *((_DWORD *)this + 5);
    v13[4] = v12[2];
    sub_620050D0(v10, *(_DWORD *)(v7 + 4), *(_DWORD *)(v7 + 8), v13);
    v8 = v10[0];
    if ( v10[0] == v10[1] )
    {
      v11[0] = *((_DWORD *)this + 3);
      v9 = *((_DWORD *)this + 4);
      v11[1] = a2;
      sub_62005000(v12, *(_DWORD *)(v9 + 4), *(_DWORD *)(v9 + 8), v11);
      *((_DWORD *)this + 1) = -250603774;
      return 0;
    }
    else
    {
      *a3 = *(_DWORD *)(v10[0] + 20);
      return (const char *)(*(_DWORD *)(v8 + 16) + *(_DWORD *)(*((_DWORD *)this + 6) + 12));
    }
  }
  else
  {
    *((_DWORD *)this + 1) = -250603775;
    return 0;
  }
}

/* ===== ?GetStrFromIdx@CIdxRead@@QBEHHPADK@Z ===== */
/* 620026B0..6200271F  111 B */
int __thiscall CIdxRead::GetStrFromIdx(CIdxRead *this, int a2, char *lp, UINT_PTR ucb)
{
  char *v5; // edi
  const char *StrFromIdx; // esi
  int result; // eax

  v5 = lp;
  *lp = 0;
  lp = 0;
  StrFromIdx = CIdxRead::impl_GetStrFromIdx(this, a2, (unsigned int *)&lp);
  if ( StrFromIdx )
  {
    if ( ucb >= (unsigned int)lp && !IsBadWritePtr(v5, ucb) )
    {
      result = 1;
      qmemcpy(v5, StrFromIdx, (unsigned int)lp);
      return result;
    }
    *((_DWORD *)this + 1) = -250607359;
  }
  return 0;
}

/* ===== ?impl_GetStrFromKey@CIdxRead@@IBEPBDPBDPAK@Z ===== */
/* 62002720..6200282F  271 B */
const char *__thiscall CIdxRead::impl_GetStrFromKey(CIdxRead *this, char *a2, unsigned int *a3)
{
  char v4; // al
  int v6; // edi
  int v7; // eax
  int v8; // ecx
  int v9; // eax
  _DWORD v10[2]; // [esp+4h] [ebp-38h] BYREF
  _DWORD v11[2]; // [esp+Ch] [ebp-30h] BYREF
  _DWORD v12[4]; // [esp+14h] [ebp-28h] BYREF
  _DWORD v13[6]; // [esp+24h] [ebp-18h] BYREF

  v4 = *((_BYTE *)this + 8);
  *((_DWORD *)this + 1) = 0;
  if ( (v4 & 2) != 0 )
  {
    if ( a2 && *a2 )
    {
      v6 = *((_DWORD *)this + 3);
      v13[3] = v12[1];
      v13[1] = sub_62001E70(a2) | 0x80000000;
      v13[4] = v12[2];
      v13[2] = v12[0];
      v13[5] = v12[3];
      v7 = *((_DWORD *)this + 5);
      v13[0] = v6;
      sub_620050D0(v10, *(_DWORD *)(v7 + 4), *(_DWORD *)(v7 + 8), v13);
      v8 = v10[0];
      if ( v10[0] == v10[1] )
      {
        v11[0] = *((_DWORD *)this + 3);
        v9 = *((_DWORD *)this + 4);
        v11[1] = a2;
        sub_62005000(v12, *(_DWORD *)(v9 + 4), *(_DWORD *)(v9 + 8), v11);
        *((_DWORD *)this + 1) = -250603517;
        return 0;
      }
      else
      {
        *a3 = *(_DWORD *)(v10[0] + 20);
        return (const char *)(*(_DWORD *)(v8 + 16) + *(_DWORD *)(*((_DWORD *)this + 6) + 12));
      }
    }
    else
    {
      *((_DWORD *)this + 1) = -250603518;
      return 0;
    }
  }
  else
  {
    *((_DWORD *)this + 1) = -250603519;
    return 0;
  }
}

/* ===== ?GetStrFromKey@CIdxRead@@QBEHPBDPADK@Z ===== */
/* 62002830..6200289F  111 B */
int __thiscall CIdxRead::GetStrFromKey(CIdxRead *this, char *a2, char *lp, UINT_PTR ucb)
{
  char *v5; // edi
  const char *StrFromKey; // esi
  int result; // eax

  v5 = lp;
  *lp = 0;
  lp = 0;
  StrFromKey = CIdxRead::impl_GetStrFromKey(this, a2, (unsigned int *)&lp);
  if ( StrFromKey )
  {
    if ( ucb >= (unsigned int)lp && !IsBadWritePtr(v5, ucb) )
    {
      result = 1;
      qmemcpy(v5, StrFromKey, (unsigned int)lp);
      return result;
    }
    *((_DWORD *)this + 1) = -250607103;
  }
  return 0;
}

/* ===== ?GetIntFromIdx@CIdxRead@@QBEHH@Z ===== */
/* 620028A0..6200290D  109 B */
unsigned int __thiscall CIdxRead::GetIntFromIdx(CIdxRead *this, char *EndPtr)
{
  const char *StrFromIdx; // esi
  int v3; // edi
  unsigned int v5; // [esp+4h] [ebp-4h] BYREF

  v5 = 0;
  StrFromIdx = CIdxRead::impl_GetStrFromIdx(this, (int)EndPtr, &v5);
  if ( !StrFromIdx )
    return 0;
  EndPtr = 0;
  v3 = strtol(StrFromIdx, &EndPtr, 0);
  if ( v3 == 0x7FFFFFFF && *_errno() == 34 )
    return strtoul(StrFromIdx, &EndPtr, 0);
  return v3;
}

/* ===== ?GetIntFromKey@CIdxRead@@QBEHPBD@Z ===== */
/* 62002910..6200297D  109 B */
unsigned int __thiscall CIdxRead::GetIntFromKey(CIdxRead *this, char *EndPtr)
{
  const char *StrFromKey; // esi
  int v3; // edi
  unsigned int v5; // [esp+4h] [ebp-4h] BYREF

  v5 = 0;
  StrFromKey = CIdxRead::impl_GetStrFromKey(this, EndPtr, &v5);
  if ( !StrFromKey )
    return 0;
  EndPtr = 0;
  v3 = strtol(StrFromKey, &EndPtr, 0);
  if ( v3 == 0x7FFFFFFF && *_errno() == 34 )
    return strtoul(StrFromKey, &EndPtr, 0);
  return v3;
}

/* ===== sub_62002980 ===== */
/* 62002980..62002993  19 B */
int __thiscall sub_62002980(_DWORD *this)
{
  int v1; // edx

  v1 = this[1];
  if ( v1 )
    return (this[2] - v1) >> 3;
  else
    return 0;
}

/* ===== sub_620029A0 ===== */
/* 620029A0..62002A7E  222 B */
void __thiscall sub_620029A0(int this)
{
  _DWORD *v2; // edi
  int v3; // ecx
  _DWORD *v4; // eax
  void *i; // ebx
  int v6; // eax
  _DWORD *v7; // edi
  _DWORD *v8; // eax
  _DWORD *v9; // ebx
  void *v10; // esi
  _DWORD *v11; // [esp+10h] [ebp-8h] BYREF
  char v12[4]; // [esp+14h] [ebp-4h] BYREF

  v2 = *(_DWORD **)(this + 4);
  v3 = *(_DWORD *)(this + 12);
  v4 = (_DWORD *)*v2;
  v11 = (_DWORD *)*v2;
  if ( v3 )
  {
    v6 = dword_620305E4;
    v7 = (_DWORD *)v2[1];
    for ( i = v7; v7 != (_DWORD *)dword_620305E4; i = v7 )
    {
      sub_62003C40(v7[2]);
      v7 = (_DWORD *)*v7;
      sub_6200DC70(i);
      v6 = dword_620305E4;
    }
    *(_DWORD *)(*(_DWORD *)(this + 4) + 4) = v6;
    v8 = *(_DWORD **)(this + 4);
    *(_DWORD *)(this + 12) = 0;
    *v8 = v8;
    *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = *(_DWORD *)(this + 4);
  }
  else if ( v4 != v2 )
  {
    do
    {
      v9 = v4;
      sub_620049D0(&v11);
      sub_62003840(v12, v9);
      v4 = v11;
    }
    while ( v11 != v2 );
  }
  sub_6200DC70(*(LPVOID *)(this + 4));
  *(_DWORD *)(this + 4) = 0;
  *(_DWORD *)(this + 12) = 0;
  v10 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&v11);
  if ( !--dword_620305E0 )
  {
    v10 = (void *)dword_620305E4;
    dword_620305E4 = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&v11);
  if ( v10 )
    sub_6200DC70(v10);
}

/* ===== sub_62002A80 ===== */
/* 62002A80..62002B5E  222 B */
void __thiscall sub_62002A80(int this)
{
  _DWORD *v2; // edi
  int v3; // ecx
  _DWORD *v4; // eax
  void *i; // ebx
  int v6; // eax
  _DWORD *v7; // edi
  _DWORD *v8; // eax
  _DWORD *v9; // ebx
  void *v10; // esi
  _DWORD *v11; // [esp+10h] [ebp-8h] BYREF
  char v12[4]; // [esp+14h] [ebp-4h] BYREF

  v2 = *(_DWORD **)(this + 4);
  v3 = *(_DWORD *)(this + 12);
  v4 = (_DWORD *)*v2;
  v11 = (_DWORD *)*v2;
  if ( v3 )
  {
    v6 = dword_620305EC;
    v7 = (_DWORD *)v2[1];
    for ( i = v7; v7 != (_DWORD *)dword_620305EC; i = v7 )
    {
      sub_62004390(v7[2]);
      v7 = (_DWORD *)*v7;
      sub_6200DC70(i);
      v6 = dword_620305EC;
    }
    *(_DWORD *)(*(_DWORD *)(this + 4) + 4) = v6;
    v8 = *(_DWORD **)(this + 4);
    *(_DWORD *)(this + 12) = 0;
    *v8 = v8;
    *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = *(_DWORD *)(this + 4);
  }
  else if ( v4 != v2 )
  {
    do
    {
      v9 = v4;
      sub_62004A20(&v11);
      sub_62003F90(v12, v9);
      v4 = v11;
    }
    while ( v11 != v2 );
  }
  sub_6200DC70(*(LPVOID *)(this + 4));
  *(_DWORD *)(this + 4) = 0;
  *(_DWORD *)(this + 12) = 0;
  v10 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&v11);
  if ( !--dword_620305E8 )
  {
    v10 = (void *)dword_620305EC;
    dword_620305EC = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&v11);
  if ( v10 )
    sub_6200DC70(v10);
}

/* ===== sub_62002B60 ===== */
/* 62002B60..62002DAC  588 B */
int __thiscall sub_62002B60(int this, _DWORD *a2, char *a3, char *a4)
{
  int v4; // ebx
  int result; // eax
  unsigned int v7; // edi
  int v8; // edx
  unsigned int v9; // ecx
  int v10; // eax
  int v11; // eax
  _DWORD *v12; // eax
  _DWORD *v13; // ecx
  _DWORD *m; // ebx
  int v15; // ecx
  _DWORD *v16; // edx
  int v17; // ecx
  int v18; // ecx
  _DWORD *v19; // edx
  int v20; // eax
  int v21; // edi
  _DWORD *v22; // edx
  _DWORD *v23; // ecx
  char *v24; // ecx
  char *k; // eax
  int v26; // edx
  char *v27; // ecx
  _DWORD *v28; // edx
  _DWORD *i; // ecx
  _DWORD *v30; // ecx
  _DWORD *j; // eax
  int v32; // edx
  char *v33; // ecx
  int v34; // [esp+10h] [ebp-4h]

  v4 = (int)a3;
  result = *(_DWORD *)(this + 8);
  v7 = (a4 - a3) >> 3;
  if ( (*(_DWORD *)(this + 12) - result) >> 3 >= v7 )
  {
    if ( (result - (int)a2) >> 3 >= v7 )
    {
      if ( !v7 )
        return result;
      v21 = 8 * v7;
      v28 = *(_DWORD **)(this + 8);
      for ( i = (_DWORD *)(result - v21); i != (_DWORD *)result; v28 += 2 )
      {
        if ( v28 )
        {
          *v28 = *i;
          v28[1] = i[1];
          v4 = (int)a3;
        }
        i += 2;
      }
      v30 = *(_DWORD **)(this + 8);
      for ( j = &v30[v21 / 0xFFFFFFFC]; j != a2; v30[1] = j[1] )
      {
        v32 = *(j - 2);
        j -= 2;
        v30 -= 2;
        *v30 = v32;
      }
      result = v4;
      if ( (char *)v4 != a4 )
      {
        v33 = (char *)a2 - v4;
        do
        {
          *(_DWORD *)&v33[result] = *(_DWORD *)result;
          *(_DWORD *)&v33[result + 4] = *(_DWORD *)(result + 4);
          result += 8;
        }
        while ( (char *)result != a4 );
      }
    }
    else
    {
      v21 = 8 * v7;
      v22 = &a2[v21 / 4u];
      if ( a2 != (_DWORD *)result )
      {
        v23 = a2;
        do
        {
          if ( v22 )
          {
            *v22 = *v23;
            v22[1] = v23[1];
            v4 = (int)a3;
          }
          v23 += 2;
          v22 += 2;
        }
        while ( v23 != (_DWORD *)result );
      }
      v24 = *(char **)(this + 8);
      for ( k = (char *)(v4 + 8 * ((v24 - (char *)a2) >> 3)); k != a4; v24 += 8 )
      {
        if ( v24 )
        {
          *(_DWORD *)v24 = *(_DWORD *)k;
          *((_DWORD *)v24 + 1) = *((_DWORD *)k + 1);
        }
        k += 8;
      }
      v26 = v4 + 8 * ((*(_DWORD *)(this + 8) - (int)a2) >> 3);
      result = v4;
      if ( v4 != v26 )
      {
        v27 = (char *)a2 - v4;
        do
        {
          *(_DWORD *)&v27[result] = *(_DWORD *)result;
          *(_DWORD *)&v27[result + 4] = *(_DWORD *)(result + 4);
          result += 8;
        }
        while ( result != v26 );
        result = v21 + *(_DWORD *)(this + 8);
        *(_DWORD *)(this + 8) = result;
        return result;
      }
    }
    *(_DWORD *)(this + 8) += v21;
    return result;
  }
  v8 = *(_DWORD *)(this + 4);
  if ( !v8 || (v9 = (result - v8) >> 3, v7 >= v9) )
    v9 = (a4 - a3) >> 3;
  if ( v8 )
    v10 = (result - v8) >> 3;
  else
    v10 = 0;
  v11 = v9 + v10;
  v34 = v11;
  if ( v11 < 0 )
    v11 = 0;
  v12 = (_DWORD *)sub_6200DBE0(8 * v11);
  v13 = *(_DWORD **)(this + 4);
  for ( m = v12; v13 != a2; v12 += 2 )
  {
    if ( v12 )
    {
      *v12 = *v13;
      v12[1] = v13[1];
    }
    v13 += 2;
  }
  if ( a3 != a4 )
  {
    v15 = a3 - (char *)v12;
    do
    {
      if ( v12 )
      {
        *v12 = *(_DWORD *)((char *)v12 + v15);
        v12[1] = *(_DWORD *)((char *)v12 + v15 + 4);
      }
      v12 += 2;
    }
    while ( (char *)v12 + v15 != a4 );
  }
  v16 = *(_DWORD **)(this + 8);
  if ( a2 != v16 )
  {
    v17 = (char *)a2 - (char *)v12;
    do
    {
      if ( v12 )
      {
        *v12 = *(_DWORD *)((char *)v12 + v17);
        v12[1] = *(_DWORD *)((char *)v12 + v17 + 4);
      }
      v12 += 2;
    }
    while ( (_DWORD *)((char *)v12 + v17) != v16 );
  }
  sub_6200DC70(*(LPVOID *)(this + 4));
  *(_DWORD *)(this + 12) = &m[2 * v34];
  v18 = *(_DWORD *)(this + 4);
  if ( v18 )
  {
    v20 = *(_DWORD *)(this + 8);
    *(_DWORD *)(this + 4) = m;
    result = v7 + ((v20 - v18) >> 3);
    v19 = &m[2 * result];
  }
  else
  {
    *(_DWORD *)(this + 4) = m;
    result = (a4 - a3) >> 3;
    v19 = &m[2 * v7];
  }
  *(_DWORD *)(this + 8) = v19;
  return result;
}

/* ===== nullsub_1 ===== */
/* 62002DB0..62002DB3  3 B */
void __stdcall nullsub_1(int a1, int a2)
{
  ;
}

/* ===== sub_62002DC0 ===== */
/* 62002DC0..62002DF4  52 B */
_DWORD *__stdcall sub_62002DC0(_DWORD *a1, _DWORD *a2, _DWORD *a3)
{
  _DWORD *v3; // ecx
  _DWORD *result; // eax

  v3 = a1;
  if ( a1 == a2 )
    return a3;
  result = a3;
  do
  {
    if ( result )
    {
      *result = *v3;
      result[1] = v3[1];
    }
    v3 += 2;
    result += 2;
  }
  while ( v3 != a2 );
  return result;
}

/* ===== sub_62002E00 ===== */
/* 62002E00..62002E21  33 B */
int __thiscall sub_62002E00(_DWORD *this)
{
  int result; // eax

  result = this[1];
  if ( result )
    return (this[2] - result) / 24;
  return result;
}

/* ===== sub_62002E30 ===== */
/* 62002E30..6200316D  829 B */
int __thiscall sub_62002E30(_DWORD *this, char *a2, int a3, char *a4)
{
  _DWORD *v4; // esi
  char *v5; // ebx
  unsigned int v6; // edi
  int v7; // ebp
  unsigned int v8; // ecx
  int v9; // edx
  unsigned int v10; // eax
  char *v11; // eax
  char *v12; // edx
  int v13; // edx
  char *v14; // ebx
  int v15; // edx
  int v16; // eax
  int result; // eax
  int v18; // ecx
  char *v20; // eax
  char *v21; // edx
  char *v22; // ebx
  char *v23; // edi
  char *j; // eax
  char *v25; // eax
  char *v26; // edx
  char *v27; // ebp
  char *v28; // edi
  char *v29; // esi
  int v30; // ecx
  char *v31; // eax
  char *v32; // edx
  char *v33; // edx
  char *v34; // eax
  char *v35; // ebp
  char *v36; // edi
  const void *v37; // esi
  unsigned int v39; // [esp+14h] [ebp-Ch]
  unsigned int v40; // [esp+18h] [ebp-8h]
  char *k; // [esp+1Ch] [ebp-4h]
  int v42; // [esp+24h] [ebp+4h]
  int i; // [esp+24h] [ebp+4h]

  v4 = this;
  v5 = (char *)this[2];
  v6 = (int)&a4[-a3] / 24;
  v39 = v6;
  if ( (this[3] - (int)v5) / 24 >= v6 )
  {
    result = 715827883 * (v5 - a2);
    if ( (v5 - a2) / 24 >= v6 )
    {
      if ( v6 )
      {
        v30 = 24 * v6;
        v31 = &v5[-24 * v6];
        v32 = v5;
        for ( i = 24 * v6; v31 != v5; v32 += 24 )
        {
          if ( v32 )
          {
            qmemcpy(v32, v31, 0x18u);
            v30 = 24 * v6;
            v4 = this;
          }
          v31 += 24;
        }
        v33 = (char *)v4[2];
        v34 = &v33[-v30];
        if ( a2 != &v33[-v30] )
        {
          do
          {
            v34 -= 24;
            v33 -= 24;
            qmemcpy(v33, v34, 0x18u);
          }
          while ( v34 != a2 );
          v30 = 24 * v6;
          v4 = this;
        }
        result = a3;
        if ( (char *)a3 != a4 )
        {
          v35 = &a2[-a3];
          do
          {
            v36 = &v35[result];
            v37 = (const void *)result;
            result += 24;
            qmemcpy(v36, v37, 0x18u);
          }
          while ( (char *)result != a4 );
          v30 = i;
          v4 = this;
        }
        v4[2] += v30;
      }
    }
    else
    {
      v42 = 24 * v6;
      v20 = &a2[24 * v6];
      if ( a2 != v5 )
      {
        v21 = a2;
        do
        {
          if ( v20 )
          {
            qmemcpy(v20, v21, 0x18u);
            v4 = this;
          }
          v21 += 24;
          v20 += 24;
        }
        while ( v21 != v5 );
      }
      v22 = (char *)v4[2];
      v23 = (char *)a3;
      for ( j = (char *)(a3 + 24 * ((v22 - a2) / 24)); j != a4; v22 += 24 )
      {
        if ( v22 )
        {
          qmemcpy(v22, j, 0x18u);
          v4 = this;
          v23 = (char *)a3;
        }
        j += 24;
      }
      v25 = v23;
      v26 = &v23[24 * ((v4[2] - (int)a2) / 24)];
      if ( v23 != v26 )
      {
        v27 = (char *)(a2 - v23);
        do
        {
          v28 = &v27[(_DWORD)v25];
          v29 = v25;
          v25 += 24;
          qmemcpy(v28, v29, 0x18u);
        }
        while ( v25 != v26 );
        v4 = this;
      }
      result = v42 + v4[2];
      v4[2] = result;
    }
  }
  else
  {
    v7 = this[1];
    if ( !v7 || (v8 = (int)&v5[-v7] / 24, v6 >= v8) )
      v8 = (int)&a4[-a3] / 24;
    if ( v7 )
      v9 = (int)&v5[-v7] / 24;
    else
      v9 = 0;
    v10 = v9 + v8;
    v40 = v9 + v8;
    if ( (int)(v9 + v8) < 0 )
      v10 = 0;
    v11 = (char *)sub_6200DBE0(24 * v10);
    v12 = (char *)v4[1];
    for ( k = v11; v12 != a2; v11 += 24 )
    {
      if ( v11 )
      {
        qmemcpy(v11, v12, 0x18u);
        v6 = v39;
        v4 = this;
      }
      v12 += 24;
    }
    if ( (char *)a3 != a4 )
    {
      v13 = a3 - (_DWORD)v11;
      do
      {
        if ( v11 )
        {
          qmemcpy(v11, &v11[v13], 0x18u);
          v6 = v39;
          v4 = this;
        }
        v11 += 24;
      }
      while ( &v11[v13] != a4 );
    }
    v14 = (char *)v4[2];
    if ( a2 != v14 )
    {
      v15 = a2 - v11;
      do
      {
        if ( v11 )
        {
          qmemcpy(v11, &v11[v15], 0x18u);
          v6 = v39;
          v4 = this;
        }
        v11 += 24;
      }
      while ( &v11[v15] != v14 );
    }
    sub_6200DC70((LPVOID)v4[1]);
    v4[3] = &k[24 * v40];
    v16 = v4[1];
    if ( v16 )
    {
      v18 = v4[2];
      v4[1] = k;
      result = (int)&k[24 * ((v18 - v16) / 24) + 24 * v6];
    }
    else
    {
      v4[1] = k;
      result = (int)&k[24 * v6];
    }
    v4[2] = result;
  }
  return result;
}

/* ===== ?Is@CIdxRead@@IBEKK@Z ===== */
/* 62003170..6200317C  12 B */
unsigned int __thiscall CIdxRead::Is(CIdxRead *this, unsigned int a2)
{
  return a2 & *((_DWORD *)this + 2);
}

/* ===== ?Set@CIdxRead@@IBEXK@Z ===== */
/* 62003180..6200318F  15 B */
void __thiscall CIdxRead::Set(CIdxRead *this, unsigned int a2)
{
  *((_DWORD *)this + 2) |= a2;
}

/* ===== sub_62003190 ===== */
/* 62003190..620031B8  40 B */
_BYTE *__thiscall sub_62003190(_BYTE *this, char *a2, char a3, _BYTE *a4)
{
  char v5; // al

  *this = *a4;
  v5 = *a2;
  this[8] = a3;
  this[1] = v5;
  sub_62003C80(this);
  return this;
}

/* ===== ?Reset@CIdxRead@@IBEXK@Z ===== */
/* 620031C0..620031D1  17 B */
void __thiscall CIdxRead::Reset(CIdxRead *this, unsigned int a2)
{
  *((_DWORD *)this + 2) &= ~a2;
}

/* ===== ?SetLastError@CIdxRead@@IBEXK@Z ===== */
/* 620031E0..620031EA  10 B */
void __thiscall CIdxRead::SetLastError(CIdxRead *this, unsigned int a2)
{
  *((_DWORD *)this + 1) = a2;
}

/* ===== sub_620031F0 ===== */
/* 620031F0..620031FE  14 B */
_DWORD *__thiscall sub_620031F0(_DWORD **this, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a2;
  *a2 = *this[1];
  return result;
}

/* ===== ?ResetLastError@CIdxRead@@IBEXXZ ===== */
/* 62003200..62003208  8 B */
void __thiscall CIdxRead::ResetLastError(CIdxRead *this)
{
  *((_DWORD *)this + 1) = 0;
}

/* ===== ?GetLastError@CIdxRead@@QBEKXZ ===== */
/* 62003210..62003214  4 B */
unsigned int __thiscall CIdxRead::GetLastError(CIdxRead *this)
{
  return *((_DWORD *)this + 1);
}

/* ===== ?CloseSection@CIdxRead@@QBEXXZ ===== */
/* 62003220..62003232  18 B */
void __thiscall CIdxRead::CloseSection(CIdxRead *this)
{
  unsigned int v1; // edx

  v1 = *((_DWORD *)this + 2) & 0xFFFFFFFD;
  *((_DWORD *)this + 3) = 0;
  *((_DWORD *)this + 2) = v1;
  *((_DWORD *)this + 1) = 0;
}

/* ===== ?GetStrFromIdx@CIdxRead@@QBEPBDH@Z ===== */
/* 62003240..6200325C  28 B */
const char *__thiscall CIdxRead::GetStrFromIdx(CIdxRead *this, int a2)
{
  unsigned int v3; // [esp+0h] [ebp-4h] BYREF

  v3 = 0;
  return CIdxRead::impl_GetStrFromIdx(this, a2, &v3);
}

/* ===== sub_62003260 ===== */
/* 62003260..6200349E  574 B */
int __thiscall sub_62003260(int this, int a2, _DWORD *a3)
{
  _DWORD *v4; // ebx
  bool v5; // al
  _DWORD *v6; // ecx
  _DWORD *v7; // esi
  _DWORD *v8; // ebp
  _DWORD *v9; // eax
  _DWORD *v10; // eax
  _DWORD *v11; // ebp
  int v12; // eax
  _DWORD *v13; // ecx
  _DWORD *v14; // eax
  _DWORD *v15; // esi
  _DWORD *v16; // eax
  _DWORD *v17; // edx
  _DWORD *v18; // ecx
  int v19; // ecx
  int result; // eax
  _DWORD *v21; // edx
  int v22; // edx
  int v23; // edx
  _DWORD *v24; // [esp+10h] [ebp-4h] BYREF

  v4 = a3;
  v5 = 1;
  v6 = *(_DWORD **)(this + 4);
  v7 = v6;
  v8 = (_DWORD *)v6[1];
  while ( v8 != (_DWORD *)dword_620305E4 )
  {
    v7 = v8;
    v5 = *a3 < v8[3];
    if ( *a3 >= v8[3] )
      v8 = (_DWORD *)v8[2];
    else
      v8 = (_DWORD *)*v8;
  }
  if ( *(_BYTE *)(this + 8) )
  {
    v9 = (_DWORD *)sub_62004810(v7, 0);
    a3 = v9;
    *v9 = dword_620305E4;
    v9[2] = dword_620305E4;
    sub_62004AB0(v9 + 3, v4);
    v10 = *(_DWORD **)(this + 4);
    ++*(_DWORD *)(this + 12);
    if ( v7 == v10 || v8 != (_DWORD *)dword_620305E4 || *v4 < v7[3] )
    {
      v13 = a3;
      *v7 = a3;
      v14 = *(_DWORD **)(this + 4);
      if ( v7 == v14 )
      {
        v14[1] = v13;
        *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = v13;
      }
      else if ( v7 == (_DWORD *)*v14 )
      {
        *v14 = a3;
      }
      v11 = a3;
    }
    else
    {
      v11 = a3;
      v7[2] = a3;
      v12 = *(_DWORD *)(this + 4);
      if ( v7 == *(_DWORD **)(v12 + 8) )
        *(_DWORD *)(v12 + 8) = v11;
    }
    v15 = v11;
    while ( v15 != *(_DWORD **)(*(_DWORD *)(this + 4) + 4) )
    {
      v16 = (_DWORD *)v15[1];
      if ( v16[5] )
        break;
      v17 = (_DWORD *)v16[1];
      v18 = (_DWORD *)*v17;
      if ( v16 == (_DWORD *)*v17 )
      {
        v19 = v17[2];
        if ( *(_DWORD *)(v19 + 20) )
        {
          if ( v15 == (_DWORD *)v16[2] )
          {
            v15 = (_DWORD *)v15[1];
            sub_62004750(v16);
          }
          *(_DWORD *)(v15[1] + 20) = 1;
          *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 20) = 0;
          sub_620047B0(*(_DWORD *)(v15[1] + 4));
        }
        else
        {
          v16[5] = 1;
          *(_DWORD *)(v19 + 20) = 1;
          *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 20) = 0;
          v15 = *(_DWORD **)(v15[1] + 4);
        }
      }
      else if ( v18[5] )
      {
        if ( v15 == (_DWORD *)*v16 )
        {
          v15 = (_DWORD *)v15[1];
          sub_620047B0(v16);
        }
        *(_DWORD *)(v15[1] + 20) = 1;
        *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 20) = 0;
        sub_62004750(*(_DWORD *)(v15[1] + 4));
      }
      else
      {
        v16[5] = 1;
        v18[5] = 1;
        *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 20) = 0;
        v15 = *(_DWORD **)(v15[1] + 4);
      }
    }
    *(_DWORD *)(*(_DWORD *)(*(_DWORD *)(this + 4) + 4) + 20) = 1;
    result = a2;
    *(_DWORD *)a2 = v11;
    *(_BYTE *)(a2 + 4) = 1;
  }
  else
  {
    v21 = v7;
    v24 = v7;
    if ( v5 )
    {
      if ( v7 == (_DWORD *)*v6 )
      {
        v22 = *(_DWORD *)sub_62003D20(&a3, v8, v7, a3);
        result = a2;
        *(_DWORD *)a2 = v22;
        *(_BYTE *)(a2 + 4) = 1;
        return result;
      }
      sub_62004830(&v24);
      v21 = v24;
    }
    if ( v21[3] >= *v4 )
    {
      result = a2;
      *(_DWORD *)a2 = v21;
      *(_BYTE *)(a2 + 4) = 0;
    }
    else
    {
      v23 = *(_DWORD *)sub_62003D20(&a3, v8, v7, v4);
      result = a2;
      *(_DWORD *)a2 = v23;
      *(_BYTE *)(a2 + 4) = 1;
    }
  }
  return result;
}

/* ===== ?GetStrFromKey@CIdxRead@@QBEPBDPBD@Z ===== */
/* 620034A0..620034BC  28 B */
const char *__thiscall CIdxRead::GetStrFromKey(CIdxRead *this, char *a2)
{
  unsigned int v3; // [esp+0h] [ebp-4h] BYREF

  v3 = 0;
  return CIdxRead::impl_GetStrFromKey(this, a2, &v3);
}

/* ===== ?SetLastError@CIpfRead@@IAEXK@Z ===== */
/* 620034C0..620034CA  10 B */
void __thiscall CIpfRead::SetLastError(CIpfRead *this, unsigned int a2)
{
  *((_DWORD *)this + 1) = a2;
}

/* ===== ?ResetLastError@CIpfRead@@IAEXXZ ===== */
/* 620034D0..620034D8  8 B */
void __thiscall CIpfRead::ResetLastError(CIpfRead *this)
{
  *((_DWORD *)this + 1) = 0;
}

/* ===== ?GetLastError@CIpfRead@@QAEKXZ ===== */
/* 620034E0..620034E4  4 B */
unsigned int __thiscall CIpfRead::GetLastError(CIpfRead *this)
{
  return *((_DWORD *)this + 1);
}

/* ===== ??_FCIpfRead@@QAEXXZ ===== */
/* 620034F0..620034F8  8 B */
void __thiscall CIpfRead::`default constructor closure'(CIpfRead *this)
{
  CIpfRead::CIpfRead(this, 0);
}

/* ===== ??0CRITICAL_SECTIONEX@AdmCMem@@QAE@XZ ===== */
/* 62003500..6200350E  14 B */
LPCRITICAL_SECTION __thiscall AdmCMem::CRITICAL_SECTIONEX::CRITICAL_SECTIONEX(LPCRITICAL_SECTION lpCriticalSection)
{
  InitializeCriticalSection(lpCriticalSection);
  return lpCriticalSection;
}

/* ===== ??1CRITICAL_SECTIONEX@AdmCMem@@QAE@XZ ===== */
/* 62003510..62003518  8 B */
void __thiscall AdmCMem::CRITICAL_SECTIONEX::~CRITICAL_SECTIONEX(LPCRITICAL_SECTION lpCriticalSection)
{
  DeleteCriticalSection(lpCriticalSection);
}

/* ===== ??4CRITICAL_SECTIONEX@AdmCMem@@QAEAAU01@ABU01@@Z ===== */
/* 62003520..62003536  22 B */
void *__thiscall AdmCMem::CRITICAL_SECTIONEX::operator=(void *this, const void *a2)
{
  void *result; // eax

  result = this;
  qmemcpy(this, a2, 0x18u);
  return result;
}

/* ===== ?SetLastError@CMem@@AAEXK@Z ===== */
/* 62003540..6200354A  10 B */
void __thiscall CMem::SetLastError(CMem *this, unsigned int a2)
{
  *((_DWORD *)this + 1) = a2;
}

/* ===== ?ResetLastError@CMem@@AAEXXZ ===== */
/* 62003550..62003558  8 B */
void __thiscall CMem::ResetLastError(CMem *this)
{
  *((_DWORD *)this + 1) = 0;
}

/* ===== ?GetPtr@CMem@@QBEPAXXZ ===== */
/* 62003560..62003564  4 B */
void *__thiscall CMem::GetPtr(CMem *this)
{
  return (void *)*((_DWORD *)this + 3);
}

/* ===== ?GetSize@CMem@@QBEIXZ ===== */
/* 62003570..62003574  4 B */
unsigned int __thiscall CMem::GetSize(CMem *this)
{
  return *((_DWORD *)this + 4);
}

/* ===== ?GetLastError@CMem@@QBEKXZ ===== */
/* 62003580..62003584  4 B */
unsigned int __thiscall CMem::GetLastError(CMem *this)
{
  return *((_DWORD *)this + 1);
}

/* ===== sub_62003590 ===== */
/* 62003590..620035B8  40 B */
_BYTE *__thiscall sub_62003590(_BYTE *this, char *a2, char a3, _BYTE *a4)
{
  char v5; // al

  *this = *a4;
  v5 = *a2;
  this[8] = a3;
  this[1] = v5;
  sub_620043D0(this);
  return this;
}

/* ===== sub_620035C0 ===== */
/* 620035C0..620035CE  14 B */
_DWORD *__thiscall sub_620035C0(_DWORD **this, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a2;
  *a2 = *this[1];
  return result;
}

/* ===== sub_620035D0 ===== */
/* 620035D0..62003835  613 B */
int __thiscall sub_620035D0(int this, int a2, _QWORD *a3)
{
  _QWORD *v4; // ebx
  char v5; // al
  int *v6; // ecx
  int *v7; // esi
  int *v8; // ebp
  _DWORD *v9; // eax
  int *v10; // eax
  _QWORD *v11; // ebp
  int v12; // eax
  _QWORD *v13; // ecx
  int *v14; // eax
  _QWORD *v15; // esi
  _DWORD *v16; // eax
  _DWORD *v17; // edx
  _DWORD *v18; // ecx
  int v19; // ecx
  int result; // eax
  int *v21; // edx
  int v22; // edx
  int v23; // ecx
  int *v24; // [esp+10h] [ebp-4h] BYREF

  v4 = a3;
  v5 = 1;
  v6 = *(int **)(this + 4);
  v7 = v6;
  v8 = (int *)v6[1];
  while ( v8 != (int *)dword_620305EC )
  {
    v7 = v8;
    if ( *a3 >= *((_QWORD *)v8 + 2) )
    {
      v8 = (int *)v8[2];
      v5 = 0;
    }
    else
    {
      v8 = (int *)*v8;
      v5 = 1;
    }
  }
  if ( *(_BYTE *)(this + 8) )
  {
    v9 = (_DWORD *)sub_62004950(v7, 0);
    a3 = v9;
    *v9 = dword_620305EC;
    v9[2] = dword_620305EC;
    sub_62004AD0(v9 + 4, v4);
    v10 = *(int **)(this + 4);
    ++*(_DWORD *)(this + 12);
    if ( v7 == v10 || v8 != (int *)dword_620305EC || *v4 < *((_QWORD *)v7 + 2) )
    {
      v13 = a3;
      *v7 = (int)a3;
      v14 = *(int **)(this + 4);
      if ( v7 == v14 )
      {
        v14[1] = (int)v13;
        *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = v13;
      }
      else if ( v7 == (int *)*v14 )
      {
        *v14 = (int)a3;
      }
      v11 = a3;
    }
    else
    {
      v11 = a3;
      v7[2] = (int)a3;
      v12 = *(_DWORD *)(this + 4);
      if ( v7 == *(int **)(v12 + 8) )
        *(_DWORD *)(v12 + 8) = v11;
    }
    v15 = v11;
    while ( v15 != *(_QWORD **)(*(_DWORD *)(this + 4) + 4) )
    {
      v16 = (_DWORD *)*((_DWORD *)v15 + 1);
      if ( v16[10] )
        break;
      v17 = (_DWORD *)v16[1];
      v18 = (_DWORD *)*v17;
      if ( v16 == (_DWORD *)*v17 )
      {
        v19 = v17[2];
        if ( *(_DWORD *)(v19 + 40) )
        {
          if ( v15 == (_QWORD *)v16[2] )
          {
            v15 = (_QWORD *)*((_DWORD *)v15 + 1);
            sub_62004890(v16);
          }
          *(_DWORD *)(*((_DWORD *)v15 + 1) + 40) = 1;
          *(_DWORD *)(*(_DWORD *)(*((_DWORD *)v15 + 1) + 4) + 40) = 0;
          sub_620048F0(*(_DWORD *)(*((_DWORD *)v15 + 1) + 4));
        }
        else
        {
          v16[10] = 1;
          *(_DWORD *)(v19 + 40) = 1;
          *(_DWORD *)(*(_DWORD *)(*((_DWORD *)v15 + 1) + 4) + 40) = 0;
          v15 = *(_QWORD **)(*((_DWORD *)v15 + 1) + 4);
        }
      }
      else if ( v18[10] )
      {
        if ( v15 == (_QWORD *)*v16 )
        {
          v15 = (_QWORD *)*((_DWORD *)v15 + 1);
          sub_620048F0(v16);
        }
        *(_DWORD *)(*((_DWORD *)v15 + 1) + 40) = 1;
        *(_DWORD *)(*(_DWORD *)(*((_DWORD *)v15 + 1) + 4) + 40) = 0;
        sub_62004890(*(_DWORD *)(*((_DWORD *)v15 + 1) + 4));
      }
      else
      {
        v16[10] = 1;
        v18[10] = 1;
        *(_DWORD *)(*(_DWORD *)(*((_DWORD *)v15 + 1) + 4) + 40) = 0;
        v15 = *(_QWORD **)(*((_DWORD *)v15 + 1) + 4);
      }
    }
    *(_DWORD *)(*(_DWORD *)(*(_DWORD *)(this + 4) + 4) + 40) = 1;
    result = a2;
    *(_DWORD *)a2 = v11;
    *(_BYTE *)(a2 + 4) = 1;
  }
  else
  {
    v21 = v7;
    v24 = v7;
    if ( v5 )
    {
      if ( v7 == (int *)*v6 )
      {
        v22 = *(_DWORD *)sub_62004470(&a3, v8, v7, a3);
        result = a2;
        *(_DWORD *)a2 = v22;
        *(_BYTE *)(a2 + 4) = 1;
        return result;
      }
      sub_62004970(&v24);
      v21 = v24;
    }
    if ( *((_QWORD *)v21 + 2) >= *v4 )
    {
      result = a2;
      *(_DWORD *)a2 = v21;
      *(_BYTE *)(a2 + 4) = 0;
    }
    else
    {
      v23 = *(_DWORD *)sub_62004470(&a3, v8, v7, v4);
      result = a2;
      *(_DWORD *)a2 = v23;
      *(_BYTE *)(a2 + 4) = 1;
    }
  }
  return result;
}

/* ===== sub_62003840 ===== */
/* 62003840..62003C3D  1021 B */
_DWORD *__thiscall sub_62003840(_DWORD *this, _DWORD *a2, _DWORD *a3)
{
  _DWORD *v3; // edi
  _DWORD *v4; // esi
  _DWORD *v5; // ebx
  _DWORD *v6; // ebp
  _DWORD *v7; // eax
  _DWORD *i; // ecx
  _DWORD *v9; // edx
  _DWORD *v10; // ebp
  int v11; // eax
  _DWORD *v12; // eax
  int v13; // eax
  _DWORD *v14; // ecx
  int v15; // eax
  _DWORD *v16; // eax
  _DWORD *v17; // eax
  _DWORD *v18; // ecx
  _DWORD *v19; // eax
  int v20; // ebp
  _DWORD *j; // ecx
  _DWORD *v22; // eax
  int v23; // ecx
  _DWORD *v24; // eax
  int v25; // eax
  _DWORD *v26; // ecx
  int v27; // edx
  _DWORD *v28; // edx
  _DWORD *v29; // eax
  int v30; // ecx
  int v31; // edx
  int v32; // edx
  _DWORD *v33; // edx
  int v34; // ecx
  int v35; // edx
  int v36; // edx
  _DWORD *v37; // edx
  _DWORD *v38; // eax
  _DWORD *v39; // ecx
  int v40; // edx
  _DWORD *v41; // edx
  _DWORD *v42; // ecx
  int v43; // edx
  _DWORD *v44; // edx
  int v45; // edx
  int v46; // edx
  _DWORD *v47; // edx
  _DWORD *v48; // ecx
  _DWORD *result; // eax
  _DWORD *v51; // [esp+14h] [ebp-Ch]
  _DWORD *v52; // [esp+18h] [ebp-8h]
  char v53[4]; // [esp+1Ch] [ebp-4h] BYREF

  v3 = a3;
  sub_620049D0(&a3);
  v4 = (_DWORD *)*v3;
  v5 = v3 + 2;
  v51 = v3;
  v6 = v3 + 2;
  if ( *v3 == dword_620305E4 )
  {
    v4 = (_DWORD *)*v5;
  }
  else
  {
    v7 = (_DWORD *)*v5;
    if ( *v5 != dword_620305E4 )
    {
      for ( i = (_DWORD *)*v7; i != (_DWORD *)dword_620305E4; i = (_DWORD *)*i )
        v7 = i;
      v4 = (_DWORD *)v7[2];
      v6 = v7 + 2;
      v51 = v7;
    }
  }
  std::_Lockit::_Lockit((std::_Lockit *)v53);
  v9 = v51;
  if ( v51 == v3 )
  {
    v14 = this;
    v4[1] = v51[1];
    v15 = this[1];
    if ( *(_DWORD **)(v15 + 4) == v3 )
    {
      *(_DWORD *)(v15 + 4) = v4;
    }
    else
    {
      v16 = (_DWORD *)v3[1];
      if ( (_DWORD *)*v16 == v3 )
        *v16 = v4;
      else
        v16[2] = v4;
    }
    v17 = (_DWORD *)this[1];
    v52 = v17;
    if ( (_DWORD *)*v17 == v3 )
    {
      if ( *v5 == dword_620305E4 )
      {
        *v17 = v3[1];
      }
      else
      {
        v18 = v4;
        if ( *v4 != dword_620305E4 )
        {
          v19 = (_DWORD *)*v4;
          do
          {
            v18 = v19;
            v19 = (_DWORD *)*v19;
          }
          while ( v19 != (_DWORD *)dword_620305E4 );
          v17 = v52;
        }
        *v17 = v18;
        v14 = this;
      }
    }
    v20 = v14[1];
    if ( *(_DWORD **)(v20 + 8) == v3 )
    {
      if ( *v3 == dword_620305E4 )
      {
        j = (_DWORD *)v3[1];
      }
      else
      {
        v22 = (_DWORD *)v4[2];
        for ( j = v4; v22 != (_DWORD *)dword_620305E4; v22 = (_DWORD *)v22[2] )
          j = v22;
      }
      *(_DWORD *)(v20 + 8) = j;
    }
    v10 = this;
  }
  else
  {
    *(_DWORD *)(*v3 + 4) = v51;
    *v51 = *v3;
    if ( v51 == (_DWORD *)*v5 )
    {
      v4[1] = v51;
    }
    else
    {
      v4[1] = v51[1];
      *(_DWORD *)v51[1] = v4;
      *v6 = *v5;
      *(_DWORD *)(*v5 + 4) = v51;
    }
    v10 = this;
    v11 = this[1];
    if ( *(_DWORD **)(v11 + 4) == v3 )
    {
      *(_DWORD *)(v11 + 4) = v51;
    }
    else
    {
      v12 = (_DWORD *)v3[1];
      if ( (_DWORD *)*v12 == v3 )
        *v12 = v51;
      else
        v12[2] = v51;
    }
    v51 = v3;
    v9[1] = v3[1];
    v13 = v9[5];
    v9[5] = v3[5];
    v3[5] = v13;
    v9 = v3;
  }
  if ( v9[5] == 1 )
  {
    for ( ; v4 != *(_DWORD **)(v10[1] + 4); v4 = (_DWORD *)v4[1] )
    {
      if ( v4[5] != 1 )
        break;
      v23 = v4[1];
      v24 = *(_DWORD **)v23;
      if ( v4 == *(_DWORD **)v23 )
      {
        v24 = *(_DWORD **)(v23 + 8);
        if ( !v24[5] )
        {
          v24[5] = 1;
          *(_DWORD *)(v4[1] + 20) = 0;
          v25 = v4[1];
          v26 = *(_DWORD **)(v25 + 8);
          *(_DWORD *)(v25 + 8) = *v26;
          if ( *v26 != dword_620305E4 )
            *(_DWORD *)(*v26 + 4) = v25;
          v26[1] = *(_DWORD *)(v25 + 4);
          v27 = v10[1];
          if ( v25 == *(_DWORD *)(v27 + 4) )
          {
            *(_DWORD *)(v27 + 4) = v26;
          }
          else
          {
            v28 = *(_DWORD **)(v25 + 4);
            if ( v25 == *v28 )
              *v28 = v26;
            else
              v28[2] = v26;
          }
          *v26 = v25;
          *(_DWORD *)(v25 + 4) = v26;
          v24 = *(_DWORD **)(v4[1] + 8);
        }
        if ( *(_DWORD *)(*v24 + 20) != 1 || *(_DWORD *)(v24[2] + 20) != 1 )
        {
          if ( *(_DWORD *)(v24[2] + 20) == 1 )
          {
            *(_DWORD *)(*v24 + 20) = 1;
            v34 = *v24;
            v24[5] = 0;
            *v24 = *(_DWORD *)(v34 + 8);
            v35 = *(_DWORD *)(v34 + 8);
            if ( v35 != dword_620305E4 )
              *(_DWORD *)(v35 + 4) = v24;
            *(_DWORD *)(v34 + 4) = v24[1];
            v36 = v10[1];
            if ( v24 == *(_DWORD **)(v36 + 4) )
            {
              *(_DWORD *)(v36 + 4) = v34;
            }
            else
            {
              v37 = (_DWORD *)v24[1];
              if ( v24 == (_DWORD *)v37[2] )
                v37[2] = v34;
              else
                *v37 = v34;
            }
            *(_DWORD *)(v34 + 8) = v24;
            v24[1] = v34;
            v24 = *(_DWORD **)(v4[1] + 8);
          }
          v24[5] = *(_DWORD *)(v4[1] + 20);
          *(_DWORD *)(v4[1] + 20) = 1;
          *(_DWORD *)(v24[2] + 20) = 1;
          v38 = (_DWORD *)v4[1];
          v39 = (_DWORD *)v38[2];
          v38[2] = *v39;
          if ( *v39 != dword_620305E4 )
            *(_DWORD *)(*v39 + 4) = v38;
          v39[1] = v38[1];
          v40 = v10[1];
          if ( v38 == *(_DWORD **)(v40 + 4) )
          {
            *(_DWORD *)(v40 + 4) = v39;
            *v39 = v38;
          }
          else
          {
            v41 = (_DWORD *)v38[1];
            if ( v38 == (_DWORD *)*v41 )
              *v41 = v39;
            else
              v41[2] = v39;
            *v39 = v38;
          }
LABEL_100:
          v38[1] = v39;
          break;
        }
      }
      else
      {
        if ( !v24[5] )
        {
          v24[5] = 1;
          *(_DWORD *)(v4[1] + 20) = 0;
          v29 = (_DWORD *)v4[1];
          v30 = *v29;
          *v29 = *(_DWORD *)(*v29 + 8);
          v31 = *(_DWORD *)(v30 + 8);
          if ( v31 != dword_620305E4 )
            *(_DWORD *)(v31 + 4) = v29;
          *(_DWORD *)(v30 + 4) = v29[1];
          v32 = v10[1];
          if ( v29 == *(_DWORD **)(v32 + 4) )
          {
            *(_DWORD *)(v32 + 4) = v30;
          }
          else
          {
            v33 = (_DWORD *)v29[1];
            if ( v29 == (_DWORD *)v33[2] )
              v33[2] = v30;
            else
              *v33 = v30;
          }
          *(_DWORD *)(v30 + 8) = v29;
          v29[1] = v30;
          v24 = *(_DWORD **)v4[1];
        }
        if ( *(_DWORD *)(v24[2] + 20) != 1 || *(_DWORD *)(*v24 + 20) != 1 )
        {
          if ( *(_DWORD *)(*v24 + 20) == 1 )
          {
            *(_DWORD *)(v24[2] + 20) = 1;
            v42 = (_DWORD *)v24[2];
            v24[5] = 0;
            v24[2] = *v42;
            if ( *v42 != dword_620305E4 )
              *(_DWORD *)(*v42 + 4) = v24;
            v42[1] = v24[1];
            v43 = v10[1];
            if ( v24 == *(_DWORD **)(v43 + 4) )
            {
              *(_DWORD *)(v43 + 4) = v42;
            }
            else
            {
              v44 = (_DWORD *)v24[1];
              if ( v24 == (_DWORD *)*v44 )
                *v44 = v42;
              else
                v44[2] = v42;
            }
            *v42 = v24;
            v24[1] = v42;
            v24 = *(_DWORD **)v4[1];
          }
          v24[5] = *(_DWORD *)(v4[1] + 20);
          *(_DWORD *)(v4[1] + 20) = 1;
          *(_DWORD *)(*v24 + 20) = 1;
          v38 = (_DWORD *)v4[1];
          v39 = (_DWORD *)*v38;
          *v38 = *(_DWORD *)(*v38 + 8);
          v45 = v39[2];
          if ( v45 != dword_620305E4 )
            *(_DWORD *)(v45 + 4) = v38;
          v39[1] = v38[1];
          v46 = v10[1];
          if ( v38 == *(_DWORD **)(v46 + 4) )
          {
            *(_DWORD *)(v46 + 4) = v39;
          }
          else
          {
            v47 = (_DWORD *)v38[1];
            if ( v38 == (_DWORD *)v47[2] )
              v47[2] = v39;
            else
              *v47 = v39;
          }
          v39[2] = v38;
          goto LABEL_100;
        }
      }
      v24[5] = 0;
    }
    v4[5] = 1;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)v53);
  sub_6200DC70(v51);
  v48 = a3;
  --v10[3];
  result = a2;
  *a2 = v48;
  return result;
}

/* ===== sub_62003C40 ===== */
/* 62003C40..62003C7B  59 B */
int __stdcall sub_62003C40(void *a1)
{
  int result; // eax
  void *v2; // edi
  _DWORD *v3; // esi

  result = dword_620305E4;
  v2 = a1;
  v3 = a1;
  if ( a1 != (void *)dword_620305E4 )
  {
    do
    {
      sub_62003C40(v3[2]);
      v3 = (_DWORD *)*v3;
      sub_6200DC70(v2);
      result = dword_620305E4;
      v2 = v3;
    }
    while ( v3 != (_DWORD *)dword_620305E4 );
  }
  return result;
}

/* ===== sub_62003C80 ===== */
/* 62003C80..62003D11  145 B */
_DWORD *__thiscall sub_62003C80(_DWORD *this)
{
  _DWORD *v2; // esi
  void *v3; // ebx
  int v4; // esi
  _DWORD *result; // eax
  _BYTE v6[4]; // [esp+10h] [ebp-4h] BYREF

  v2 = (_DWORD *)sub_6200DBE0(0x18u);
  v2[1] = 0;
  v2[5] = 1;
  v3 = v2;
  std::_Lockit::_Lockit((std::_Lockit *)v6);
  if ( !dword_620305E4 )
  {
    dword_620305E4 = (int)v2;
    *v2 = 0;
    v3 = 0;
    *(_DWORD *)(dword_620305E4 + 8) = 0;
  }
  ++dword_620305E0;
  std::_Lockit::~_Lockit((std::_Lockit *)v6);
  if ( v3 )
    sub_6200DC70(v3);
  v4 = dword_620305E4;
  result = (_DWORD *)sub_6200DBE0(0x18u);
  result[1] = v4;
  result[5] = 0;
  this[1] = result;
  this[3] = 0;
  *result = result;
  *(_DWORD *)(this[1] + 8) = this[1];
  return result;
}

/* ===== sub_62003D20 ===== */
/* 62003D20..62003F85  613 B */
_DWORD *__thiscall sub_62003D20(_DWORD *this, _DWORD *a2, int a3, _DWORD *a4, _DWORD *a5)
{
  _DWORD *v6; // ebp
  _DWORD *v7; // eax
  int v8; // eax
  _DWORD *v9; // eax
  _DWORD *v10; // eax
  _DWORD *v11; // ecx
  _DWORD *v12; // esi
  _DWORD *v13; // edx
  int v14; // edx
  _DWORD *v15; // ecx
  int v16; // edx
  _DWORD *v17; // edx
  _DWORD *v18; // ecx
  _DWORD *v19; // edx
  int v20; // esi
  int v21; // esi
  _DWORD *v22; // esi
  _DWORD *v23; // ecx
  int v24; // edx
  int v25; // edx
  _DWORD *v26; // edx
  int v27; // esi
  _DWORD *v28; // esi
  _DWORD *result; // eax

  v6 = (_DWORD *)sub_6200DBE0(0x18u);
  v6[1] = a4;
  v6[5] = 0;
  *v6 = dword_620305E4;
  v6[2] = dword_620305E4;
  sub_62004AB0(v6 + 3, a5);
  v7 = (_DWORD *)this[1];
  ++this[3];
  if ( a4 == v7 || a3 != dword_620305E4 || *a5 < a4[3] )
  {
    *a4 = v6;
    v9 = (_DWORD *)this[1];
    if ( a4 == v9 )
    {
      v9[1] = v6;
      *(_DWORD *)(this[1] + 8) = v6;
    }
    else if ( a4 == (_DWORD *)*v9 )
    {
      *v9 = v6;
    }
  }
  else
  {
    a4[2] = v6;
    v8 = this[1];
    if ( a4 == *(_DWORD **)(v8 + 8) )
      *(_DWORD *)(v8 + 8) = v6;
  }
  v10 = v6;
  while ( v10 != *(_DWORD **)(this[1] + 4) )
  {
    v11 = (_DWORD *)v10[1];
    if ( v11[5] )
      break;
    v12 = (_DWORD *)v11[1];
    v13 = (_DWORD *)*v12;
    if ( v11 == (_DWORD *)*v12 )
    {
      v14 = v12[2];
      if ( *(_DWORD *)(v14 + 20) )
      {
        if ( v10 == (_DWORD *)v11[2] )
        {
          v10 = (_DWORD *)v10[1];
          v15 = (_DWORD *)v11[2];
          v10[2] = *v15;
          if ( *v15 != dword_620305E4 )
            *(_DWORD *)(*v15 + 4) = v10;
          v15[1] = v10[1];
          v16 = this[1];
          if ( v10 == *(_DWORD **)(v16 + 4) )
          {
            *(_DWORD *)(v16 + 4) = v15;
          }
          else
          {
            v17 = (_DWORD *)v10[1];
            if ( v10 == (_DWORD *)*v17 )
              *v17 = v15;
            else
              v17[2] = v15;
          }
          *v15 = v10;
          v10[1] = v15;
        }
        *(_DWORD *)(v10[1] + 20) = 1;
        *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 20) = 0;
        v18 = *(_DWORD **)(v10[1] + 4);
        v19 = (_DWORD *)*v18;
        *v18 = *(_DWORD *)(*v18 + 8);
        v20 = v19[2];
        if ( v20 != dword_620305E4 )
          *(_DWORD *)(v20 + 4) = v18;
        v19[1] = v18[1];
        v21 = this[1];
        if ( v18 == *(_DWORD **)(v21 + 4) )
        {
          *(_DWORD *)(v21 + 4) = v19;
          v19[2] = v18;
        }
        else
        {
          v22 = (_DWORD *)v18[1];
          if ( v18 == (_DWORD *)v22[2] )
            v22[2] = v19;
          else
            *v22 = v19;
          v19[2] = v18;
        }
LABEL_51:
        v18[1] = v19;
        continue;
      }
      v11[5] = 1;
      *(_DWORD *)(v14 + 20) = 1;
      *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 20) = 0;
      v10 = *(_DWORD **)(v10[1] + 4);
    }
    else
    {
      if ( v13[5] )
      {
        if ( v10 == (_DWORD *)*v11 )
        {
          v10 = (_DWORD *)v10[1];
          v23 = (_DWORD *)*v11;
          *v10 = v23[2];
          v24 = v23[2];
          if ( v24 != dword_620305E4 )
            *(_DWORD *)(v24 + 4) = v10;
          v23[1] = v10[1];
          v25 = this[1];
          if ( v10 == *(_DWORD **)(v25 + 4) )
          {
            *(_DWORD *)(v25 + 4) = v23;
          }
          else
          {
            v26 = (_DWORD *)v10[1];
            if ( v10 == (_DWORD *)v26[2] )
              v26[2] = v23;
            else
              *v26 = v23;
          }
          v23[2] = v10;
          v10[1] = v23;
        }
        *(_DWORD *)(v10[1] + 20) = 1;
        *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 20) = 0;
        v18 = *(_DWORD **)(v10[1] + 4);
        v19 = (_DWORD *)v18[2];
        v18[2] = *v19;
        if ( *v19 != dword_620305E4 )
          *(_DWORD *)(*v19 + 4) = v18;
        v19[1] = v18[1];
        v27 = this[1];
        if ( v18 == *(_DWORD **)(v27 + 4) )
        {
          *(_DWORD *)(v27 + 4) = v19;
        }
        else
        {
          v28 = (_DWORD *)v18[1];
          if ( v18 == (_DWORD *)*v28 )
            *v28 = v19;
          else
            v28[2] = v19;
        }
        *v19 = v18;
        goto LABEL_51;
      }
      v11[5] = 1;
      v13[5] = 1;
      *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 20) = 0;
      v10 = *(_DWORD **)(v10[1] + 4);
    }
  }
  *(_DWORD *)(*(_DWORD *)(this[1] + 4) + 20) = 1;
  result = a2;
  *a2 = v6;
  return result;
}

/* ===== sub_62003F90 ===== */
/* 62003F90..6200438D  1021 B */
_DWORD *__thiscall sub_62003F90(_DWORD *this, _DWORD *a2, _DWORD *a3)
{
  _DWORD *v3; // edi
  _DWORD *v4; // esi
  _DWORD *v5; // ebx
  _DWORD *v6; // ebp
  _DWORD *v7; // eax
  _DWORD *i; // ecx
  _DWORD *v9; // edx
  _DWORD *v10; // ebp
  int v11; // eax
  _DWORD *v12; // eax
  int v13; // eax
  _DWORD *v14; // ecx
  int v15; // eax
  _DWORD *v16; // eax
  _DWORD *v17; // eax
  _DWORD *v18; // ecx
  _DWORD *v19; // eax
  int v20; // ebp
  _DWORD *j; // ecx
  _DWORD *v22; // eax
  int v23; // ecx
  _DWORD *v24; // eax
  int v25; // eax
  _DWORD *v26; // ecx
  int v27; // edx
  _DWORD *v28; // edx
  _DWORD *v29; // eax
  int v30; // ecx
  int v31; // edx
  int v32; // edx
  _DWORD *v33; // edx
  int v34; // ecx
  int v35; // edx
  int v36; // edx
  _DWORD *v37; // edx
  _DWORD *v38; // eax
  _DWORD *v39; // ecx
  int v40; // edx
  _DWORD *v41; // edx
  _DWORD *v42; // ecx
  int v43; // edx
  _DWORD *v44; // edx
  int v45; // edx
  int v46; // edx
  _DWORD *v47; // edx
  _DWORD *v48; // ecx
  _DWORD *result; // eax
  _DWORD *v51; // [esp+14h] [ebp-Ch]
  _DWORD *v52; // [esp+18h] [ebp-8h]
  char v53[4]; // [esp+1Ch] [ebp-4h] BYREF

  v3 = a3;
  sub_62004A20(&a3);
  v4 = (_DWORD *)*v3;
  v5 = v3 + 2;
  v51 = v3;
  v6 = v3 + 2;
  if ( *v3 == dword_620305EC )
  {
    v4 = (_DWORD *)*v5;
  }
  else
  {
    v7 = (_DWORD *)*v5;
    if ( *v5 != dword_620305EC )
    {
      for ( i = (_DWORD *)*v7; i != (_DWORD *)dword_620305EC; i = (_DWORD *)*i )
        v7 = i;
      v4 = (_DWORD *)v7[2];
      v6 = v7 + 2;
      v51 = v7;
    }
  }
  std::_Lockit::_Lockit((std::_Lockit *)v53);
  v9 = v51;
  if ( v51 == v3 )
  {
    v14 = this;
    v4[1] = v51[1];
    v15 = this[1];
    if ( *(_DWORD **)(v15 + 4) == v3 )
    {
      *(_DWORD *)(v15 + 4) = v4;
    }
    else
    {
      v16 = (_DWORD *)v3[1];
      if ( (_DWORD *)*v16 == v3 )
        *v16 = v4;
      else
        v16[2] = v4;
    }
    v17 = (_DWORD *)this[1];
    v52 = v17;
    if ( (_DWORD *)*v17 == v3 )
    {
      if ( *v5 == dword_620305EC )
      {
        *v17 = v3[1];
      }
      else
      {
        v18 = v4;
        if ( *v4 != dword_620305EC )
        {
          v19 = (_DWORD *)*v4;
          do
          {
            v18 = v19;
            v19 = (_DWORD *)*v19;
          }
          while ( v19 != (_DWORD *)dword_620305EC );
          v17 = v52;
        }
        *v17 = v18;
        v14 = this;
      }
    }
    v20 = v14[1];
    if ( *(_DWORD **)(v20 + 8) == v3 )
    {
      if ( *v3 == dword_620305EC )
      {
        j = (_DWORD *)v3[1];
      }
      else
      {
        v22 = (_DWORD *)v4[2];
        for ( j = v4; v22 != (_DWORD *)dword_620305EC; v22 = (_DWORD *)v22[2] )
          j = v22;
      }
      *(_DWORD *)(v20 + 8) = j;
    }
    v10 = this;
  }
  else
  {
    *(_DWORD *)(*v3 + 4) = v51;
    *v51 = *v3;
    if ( v51 == (_DWORD *)*v5 )
    {
      v4[1] = v51;
    }
    else
    {
      v4[1] = v51[1];
      *(_DWORD *)v51[1] = v4;
      *v6 = *v5;
      *(_DWORD *)(*v5 + 4) = v51;
    }
    v10 = this;
    v11 = this[1];
    if ( *(_DWORD **)(v11 + 4) == v3 )
    {
      *(_DWORD *)(v11 + 4) = v51;
    }
    else
    {
      v12 = (_DWORD *)v3[1];
      if ( (_DWORD *)*v12 == v3 )
        *v12 = v51;
      else
        v12[2] = v51;
    }
    v51 = v3;
    v9[1] = v3[1];
    v13 = v9[10];
    v9[10] = v3[10];
    v3[10] = v13;
    v9 = v3;
  }
  if ( v9[10] == 1 )
  {
    for ( ; v4 != *(_DWORD **)(v10[1] + 4); v4 = (_DWORD *)v4[1] )
    {
      if ( v4[10] != 1 )
        break;
      v23 = v4[1];
      v24 = *(_DWORD **)v23;
      if ( v4 == *(_DWORD **)v23 )
      {
        v24 = *(_DWORD **)(v23 + 8);
        if ( !v24[10] )
        {
          v24[10] = 1;
          *(_DWORD *)(v4[1] + 40) = 0;
          v25 = v4[1];
          v26 = *(_DWORD **)(v25 + 8);
          *(_DWORD *)(v25 + 8) = *v26;
          if ( *v26 != dword_620305EC )
            *(_DWORD *)(*v26 + 4) = v25;
          v26[1] = *(_DWORD *)(v25 + 4);
          v27 = v10[1];
          if ( v25 == *(_DWORD *)(v27 + 4) )
          {
            *(_DWORD *)(v27 + 4) = v26;
          }
          else
          {
            v28 = *(_DWORD **)(v25 + 4);
            if ( v25 == *v28 )
              *v28 = v26;
            else
              v28[2] = v26;
          }
          *v26 = v25;
          *(_DWORD *)(v25 + 4) = v26;
          v24 = *(_DWORD **)(v4[1] + 8);
        }
        if ( *(_DWORD *)(*v24 + 40) != 1 || *(_DWORD *)(v24[2] + 40) != 1 )
        {
          if ( *(_DWORD *)(v24[2] + 40) == 1 )
          {
            *(_DWORD *)(*v24 + 40) = 1;
            v34 = *v24;
            v24[10] = 0;
            *v24 = *(_DWORD *)(v34 + 8);
            v35 = *(_DWORD *)(v34 + 8);
            if ( v35 != dword_620305EC )
              *(_DWORD *)(v35 + 4) = v24;
            *(_DWORD *)(v34 + 4) = v24[1];
            v36 = v10[1];
            if ( v24 == *(_DWORD **)(v36 + 4) )
            {
              *(_DWORD *)(v36 + 4) = v34;
            }
            else
            {
              v37 = (_DWORD *)v24[1];
              if ( v24 == (_DWORD *)v37[2] )
                v37[2] = v34;
              else
                *v37 = v34;
            }
            *(_DWORD *)(v34 + 8) = v24;
            v24[1] = v34;
            v24 = *(_DWORD **)(v4[1] + 8);
          }
          v24[10] = *(_DWORD *)(v4[1] + 40);
          *(_DWORD *)(v4[1] + 40) = 1;
          *(_DWORD *)(v24[2] + 40) = 1;
          v38 = (_DWORD *)v4[1];
          v39 = (_DWORD *)v38[2];
          v38[2] = *v39;
          if ( *v39 != dword_620305EC )
            *(_DWORD *)(*v39 + 4) = v38;
          v39[1] = v38[1];
          v40 = v10[1];
          if ( v38 == *(_DWORD **)(v40 + 4) )
          {
            *(_DWORD *)(v40 + 4) = v39;
            *v39 = v38;
          }
          else
          {
            v41 = (_DWORD *)v38[1];
            if ( v38 == (_DWORD *)*v41 )
              *v41 = v39;
            else
              v41[2] = v39;
            *v39 = v38;
          }
LABEL_100:
          v38[1] = v39;
          break;
        }
      }
      else
      {
        if ( !v24[10] )
        {
          v24[10] = 1;
          *(_DWORD *)(v4[1] + 40) = 0;
          v29 = (_DWORD *)v4[1];
          v30 = *v29;
          *v29 = *(_DWORD *)(*v29 + 8);
          v31 = *(_DWORD *)(v30 + 8);
          if ( v31 != dword_620305EC )
            *(_DWORD *)(v31 + 4) = v29;
          *(_DWORD *)(v30 + 4) = v29[1];
          v32 = v10[1];
          if ( v29 == *(_DWORD **)(v32 + 4) )
          {
            *(_DWORD *)(v32 + 4) = v30;
          }
          else
          {
            v33 = (_DWORD *)v29[1];
            if ( v29 == (_DWORD *)v33[2] )
              v33[2] = v30;
            else
              *v33 = v30;
          }
          *(_DWORD *)(v30 + 8) = v29;
          v29[1] = v30;
          v24 = *(_DWORD **)v4[1];
        }
        if ( *(_DWORD *)(v24[2] + 40) != 1 || *(_DWORD *)(*v24 + 40) != 1 )
        {
          if ( *(_DWORD *)(*v24 + 40) == 1 )
          {
            *(_DWORD *)(v24[2] + 40) = 1;
            v42 = (_DWORD *)v24[2];
            v24[10] = 0;
            v24[2] = *v42;
            if ( *v42 != dword_620305EC )
              *(_DWORD *)(*v42 + 4) = v24;
            v42[1] = v24[1];
            v43 = v10[1];
            if ( v24 == *(_DWORD **)(v43 + 4) )
            {
              *(_DWORD *)(v43 + 4) = v42;
            }
            else
            {
              v44 = (_DWORD *)v24[1];
              if ( v24 == (_DWORD *)*v44 )
                *v44 = v42;
              else
                v44[2] = v42;
            }
            *v42 = v24;
            v24[1] = v42;
            v24 = *(_DWORD **)v4[1];
          }
          v24[10] = *(_DWORD *)(v4[1] + 40);
          *(_DWORD *)(v4[1] + 40) = 1;
          *(_DWORD *)(*v24 + 40) = 1;
          v38 = (_DWORD *)v4[1];
          v39 = (_DWORD *)*v38;
          *v38 = *(_DWORD *)(*v38 + 8);
          v45 = v39[2];
          if ( v45 != dword_620305EC )
            *(_DWORD *)(v45 + 4) = v38;
          v39[1] = v38[1];
          v46 = v10[1];
          if ( v38 == *(_DWORD **)(v46 + 4) )
          {
            *(_DWORD *)(v46 + 4) = v39;
          }
          else
          {
            v47 = (_DWORD *)v38[1];
            if ( v38 == (_DWORD *)v47[2] )
              v47[2] = v39;
            else
              *v47 = v39;
          }
          v39[2] = v38;
          goto LABEL_100;
        }
      }
      v24[10] = 0;
    }
    v4[10] = 1;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)v53);
  sub_6200DC70(v51);
  v48 = a3;
  --v10[3];
  result = a2;
  *a2 = v48;
  return result;
}

/* ===== sub_62004390 ===== */
/* 62004390..620043CB  59 B */
int __stdcall sub_62004390(void *a1)
{
  int result; // eax
  void *v2; // edi
  _DWORD *v3; // esi

  result = dword_620305EC;
  v2 = a1;
  v3 = a1;
  if ( a1 != (void *)dword_620305EC )
  {
    do
    {
      sub_62004390(v3[2]);
      v3 = (_DWORD *)*v3;
      sub_6200DC70(v2);
      result = dword_620305EC;
      v2 = v3;
    }
    while ( v3 != (_DWORD *)dword_620305EC );
  }
  return result;
}

/* ===== sub_620043D0 ===== */
/* 620043D0..62004461  145 B */
_DWORD *__thiscall sub_620043D0(_DWORD *this)
{
  _DWORD *v2; // esi
  void *v3; // ebx
  int v4; // esi
  _DWORD *result; // eax
  _BYTE v6[4]; // [esp+10h] [ebp-4h] BYREF

  v2 = (_DWORD *)sub_6200DBE0(0x30u);
  v2[1] = 0;
  v2[10] = 1;
  v3 = v2;
  std::_Lockit::_Lockit((std::_Lockit *)v6);
  if ( !dword_620305EC )
  {
    dword_620305EC = (int)v2;
    *v2 = 0;
    v3 = 0;
    *(_DWORD *)(dword_620305EC + 8) = 0;
  }
  ++dword_620305E8;
  std::_Lockit::~_Lockit((std::_Lockit *)v6);
  if ( v3 )
    sub_6200DC70(v3);
  v4 = dword_620305EC;
  result = (_DWORD *)sub_6200DBE0(0x30u);
  result[1] = v4;
  result[10] = 0;
  this[1] = result;
  this[3] = 0;
  *result = result;
  *(_DWORD *)(this[1] + 8) = this[1];
  return result;
}

/* ===== sub_62004470 ===== */
/* 62004470..620046E1  625 B */
_DWORD *__thiscall sub_62004470(_DWORD *this, _DWORD *a2, int a3, int a4, _QWORD *a5)
{
  _DWORD *v6; // ebp
  int v7; // eax
  int v8; // eax
  _DWORD *v9; // eax
  _DWORD *v10; // eax
  _DWORD *v11; // ecx
  _DWORD *v12; // esi
  _DWORD *v13; // edx
  int v14; // edx
  _DWORD *v15; // ecx
  int v16; // edx
  _DWORD *v17; // edx
  _DWORD *v18; // ecx
  _DWORD *v19; // edx
  int v20; // esi
  int v21; // esi
  _DWORD *v22; // esi
  _DWORD *v23; // ecx
  int v24; // edx
  int v25; // edx
  _DWORD *v26; // edx
  int v27; // esi
  _DWORD *v28; // esi
  _DWORD *result; // eax

  v6 = (_DWORD *)sub_6200DBE0(0x30u);
  v6[1] = a4;
  v6[10] = 0;
  *v6 = dword_620305EC;
  v6[2] = dword_620305EC;
  sub_62004AD0(v6 + 4, a5);
  v7 = this[1];
  ++this[3];
  if ( a4 == v7 || a3 != dword_620305EC || *a5 < *(_QWORD *)(a4 + 16) )
  {
    *(_DWORD *)a4 = v6;
    v9 = (_DWORD *)this[1];
    if ( (_DWORD *)a4 == v9 )
    {
      v9[1] = v6;
      *(_DWORD *)(this[1] + 8) = v6;
    }
    else if ( a4 == *v9 )
    {
      *v9 = v6;
    }
  }
  else
  {
    *(_DWORD *)(a4 + 8) = v6;
    v8 = this[1];
    if ( a4 == *(_DWORD *)(v8 + 8) )
      *(_DWORD *)(v8 + 8) = v6;
  }
  v10 = v6;
  while ( v10 != *(_DWORD **)(this[1] + 4) )
  {
    v11 = (_DWORD *)v10[1];
    if ( v11[10] )
      break;
    v12 = (_DWORD *)v11[1];
    v13 = (_DWORD *)*v12;
    if ( v11 == (_DWORD *)*v12 )
    {
      v14 = v12[2];
      if ( *(_DWORD *)(v14 + 40) )
      {
        if ( v10 == (_DWORD *)v11[2] )
        {
          v10 = (_DWORD *)v10[1];
          v15 = (_DWORD *)v11[2];
          v10[2] = *v15;
          if ( *v15 != dword_620305EC )
            *(_DWORD *)(*v15 + 4) = v10;
          v15[1] = v10[1];
          v16 = this[1];
          if ( v10 == *(_DWORD **)(v16 + 4) )
          {
            *(_DWORD *)(v16 + 4) = v15;
          }
          else
          {
            v17 = (_DWORD *)v10[1];
            if ( v10 == (_DWORD *)*v17 )
              *v17 = v15;
            else
              v17[2] = v15;
          }
          *v15 = v10;
          v10[1] = v15;
        }
        *(_DWORD *)(v10[1] + 40) = 1;
        *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 40) = 0;
        v18 = *(_DWORD **)(v10[1] + 4);
        v19 = (_DWORD *)*v18;
        *v18 = *(_DWORD *)(*v18 + 8);
        v20 = v19[2];
        if ( v20 != dword_620305EC )
          *(_DWORD *)(v20 + 4) = v18;
        v19[1] = v18[1];
        v21 = this[1];
        if ( v18 == *(_DWORD **)(v21 + 4) )
        {
          *(_DWORD *)(v21 + 4) = v19;
          v19[2] = v18;
        }
        else
        {
          v22 = (_DWORD *)v18[1];
          if ( v18 == (_DWORD *)v22[2] )
            v22[2] = v19;
          else
            *v22 = v19;
          v19[2] = v18;
        }
LABEL_51:
        v18[1] = v19;
        continue;
      }
      v11[10] = 1;
      *(_DWORD *)(v14 + 40) = 1;
      *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 40) = 0;
      v10 = *(_DWORD **)(v10[1] + 4);
    }
    else
    {
      if ( v13[10] )
      {
        if ( v10 == (_DWORD *)*v11 )
        {
          v10 = (_DWORD *)v10[1];
          v23 = (_DWORD *)*v11;
          *v10 = v23[2];
          v24 = v23[2];
          if ( v24 != dword_620305EC )
            *(_DWORD *)(v24 + 4) = v10;
          v23[1] = v10[1];
          v25 = this[1];
          if ( v10 == *(_DWORD **)(v25 + 4) )
          {
            *(_DWORD *)(v25 + 4) = v23;
          }
          else
          {
            v26 = (_DWORD *)v10[1];
            if ( v10 == (_DWORD *)v26[2] )
              v26[2] = v23;
            else
              *v26 = v23;
          }
          v23[2] = v10;
          v10[1] = v23;
        }
        *(_DWORD *)(v10[1] + 40) = 1;
        *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 40) = 0;
        v18 = *(_DWORD **)(v10[1] + 4);
        v19 = (_DWORD *)v18[2];
        v18[2] = *v19;
        if ( *v19 != dword_620305EC )
          *(_DWORD *)(*v19 + 4) = v18;
        v19[1] = v18[1];
        v27 = this[1];
        if ( v18 == *(_DWORD **)(v27 + 4) )
        {
          *(_DWORD *)(v27 + 4) = v19;
        }
        else
        {
          v28 = (_DWORD *)v18[1];
          if ( v18 == (_DWORD *)*v28 )
            *v28 = v19;
          else
            v28[2] = v19;
        }
        *v19 = v18;
        goto LABEL_51;
      }
      v11[10] = 1;
      v13[10] = 1;
      *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 40) = 0;
      v10 = *(_DWORD **)(v10[1] + 4);
    }
  }
  *(_DWORD *)(*(_DWORD *)(this[1] + 4) + 40) = 1;
  result = a2;
  *a2 = v6;
  return result;
}

/* ===== sub_620046F0 ===== */
/* 620046F0..62004746  86 B */
_DWORD *__thiscall sub_620046F0(int *this, _DWORD *a2, int a3)
{
  int v3; // edi
  _DWORD **v4; // edx
  _DWORD *j; // eax
  _DWORD *result; // eax
  int i; // eax

  v3 = *this;
  v4 = *(_DWORD ***)(*this + 8);
  if ( v4 == (_DWORD **)dword_620305EC )
  {
    for ( i = *(_DWORD *)(v3 + 4); *this == *(_DWORD *)(i + 8); i = *(_DWORD *)(i + 4) )
      *this = i;
    if ( *(_DWORD *)(*this + 8) != i )
      *this = i;
    result = a2;
    *a2 = v3;
  }
  else
  {
    for ( j = *v4; j != (_DWORD *)dword_620305EC; j = (_DWORD *)*j )
      v4 = (_DWORD **)j;
    result = a2;
    *this = (int)v4;
    *a2 = v3;
  }
  return result;
}

/* ===== sub_62004750 ===== */
/* 62004750..620047A2  82 B */
_DWORD *__thiscall sub_62004750(_DWORD *this, int a2)
{
  _DWORD *result; // eax
  int v3; // ecx
  _DWORD *v4; // ecx

  result = *(_DWORD **)(a2 + 8);
  *(_DWORD *)(a2 + 8) = *result;
  if ( *result != dword_620305E4 )
    *(_DWORD *)(*result + 4) = a2;
  result[1] = *(_DWORD *)(a2 + 4);
  v3 = this[1];
  if ( a2 == *(_DWORD *)(v3 + 4) )
  {
    *(_DWORD *)(v3 + 4) = result;
    *result = a2;
    *(_DWORD *)(a2 + 4) = result;
  }
  else
  {
    v4 = *(_DWORD **)(a2 + 4);
    if ( a2 == *v4 )
      *v4 = result;
    else
      v4[2] = result;
    *result = a2;
    *(_DWORD *)(a2 + 4) = result;
  }
  return result;
}

/* ===== sub_620047B0 ===== */
/* 620047B0..62004806  86 B */
int __thiscall sub_620047B0(_DWORD *this, _DWORD *a2)
{
  int result; // eax
  int v3; // esi
  int v4; // ecx
  _DWORD *v5; // ecx

  result = *a2;
  *a2 = *(_DWORD *)(*a2 + 8);
  v3 = *(_DWORD *)(result + 8);
  if ( v3 != dword_620305E4 )
    *(_DWORD *)(v3 + 4) = a2;
  *(_DWORD *)(result + 4) = a2[1];
  v4 = this[1];
  if ( a2 == *(_DWORD **)(v4 + 4) )
  {
    *(_DWORD *)(v4 + 4) = result;
    *(_DWORD *)(result + 8) = a2;
    a2[1] = result;
  }
  else
  {
    v5 = (_DWORD *)a2[1];
    if ( a2 == (_DWORD *)v5[2] )
      v5[2] = result;
    else
      *v5 = result;
    *(_DWORD *)(result + 8) = a2;
    a2[1] = result;
  }
  return result;
}

/* ===== sub_62004810 ===== */
/* 62004810..6200482B  27 B */
int __stdcall sub_62004810(int a1, int a2)
{
  int result; // eax

  result = sub_6200DBE0(0x18u);
  *(_DWORD *)(result + 4) = a1;
  *(_DWORD *)(result + 20) = a2;
  return result;
}

/* ===== sub_62004830 ===== */
/* 62004830..62004881  81 B */
_DWORD *__thiscall sub_62004830(void *this)
{
  _DWORD *v1; // eax
  _DWORD *result; // eax
  _DWORD *v3; // edx

  v1 = *(_DWORD **)this;
  if ( *(_DWORD *)(*(_DWORD *)this + 20) || *(_DWORD **)(v1[1] + 4) != v1 )
  {
    v3 = (_DWORD *)*v1;
    if ( *v1 == dword_620305E4 )
    {
      for ( result = (_DWORD *)v1[1]; *(_DWORD *)this == *result; result = (_DWORD *)result[1] )
        *(_DWORD *)this = result;
      *(_DWORD *)this = result;
    }
    else
    {
      for ( result = (_DWORD *)v3[2]; result != (_DWORD *)dword_620305E4; result = (_DWORD *)result[2] )
        v3 = result;
      *(_DWORD *)this = v3;
    }
  }
  else
  {
    result = (_DWORD *)v1[2];
    *(_DWORD *)this = result;
  }
  return result;
}

/* ===== sub_62004890 ===== */
/* 62004890..620048E2  82 B */
_DWORD *__thiscall sub_62004890(_DWORD *this, int a2)
{
  _DWORD *result; // eax
  int v3; // ecx
  _DWORD *v4; // ecx

  result = *(_DWORD **)(a2 + 8);
  *(_DWORD *)(a2 + 8) = *result;
  if ( *result != dword_620305EC )
    *(_DWORD *)(*result + 4) = a2;
  result[1] = *(_DWORD *)(a2 + 4);
  v3 = this[1];
  if ( a2 == *(_DWORD *)(v3 + 4) )
  {
    *(_DWORD *)(v3 + 4) = result;
    *result = a2;
    *(_DWORD *)(a2 + 4) = result;
  }
  else
  {
    v4 = *(_DWORD **)(a2 + 4);
    if ( a2 == *v4 )
      *v4 = result;
    else
      v4[2] = result;
    *result = a2;
    *(_DWORD *)(a2 + 4) = result;
  }
  return result;
}

/* ===== sub_620048F0 ===== */
/* 620048F0..62004946  86 B */
int __thiscall sub_620048F0(_DWORD *this, _DWORD *a2)
{
  int result; // eax
  int v3; // esi
  int v4; // ecx
  _DWORD *v5; // ecx

  result = *a2;
  *a2 = *(_DWORD *)(*a2 + 8);
  v3 = *(_DWORD *)(result + 8);
  if ( v3 != dword_620305EC )
    *(_DWORD *)(v3 + 4) = a2;
  *(_DWORD *)(result + 4) = a2[1];
  v4 = this[1];
  if ( a2 == *(_DWORD **)(v4 + 4) )
  {
    *(_DWORD *)(v4 + 4) = result;
    *(_DWORD *)(result + 8) = a2;
    a2[1] = result;
  }
  else
  {
    v5 = (_DWORD *)a2[1];
    if ( a2 == (_DWORD *)v5[2] )
      v5[2] = result;
    else
      *v5 = result;
    *(_DWORD *)(result + 8) = a2;
    a2[1] = result;
  }
  return result;
}

/* ===== sub_62004950 ===== */
/* 62004950..6200496B  27 B */
int __stdcall sub_62004950(int a1, int a2)
{
  int result; // eax

  result = sub_6200DBE0(0x30u);
  *(_DWORD *)(result + 4) = a1;
  *(_DWORD *)(result + 40) = a2;
  return result;
}

/* ===== sub_62004970 ===== */
/* 62004970..620049C1  81 B */
_DWORD *__thiscall sub_62004970(void *this)
{
  _DWORD *v1; // eax
  _DWORD *result; // eax
  _DWORD *v3; // edx

  v1 = *(_DWORD **)this;
  if ( *(_DWORD *)(*(_DWORD *)this + 40) || *(_DWORD **)(v1[1] + 4) != v1 )
  {
    v3 = (_DWORD *)*v1;
    if ( *v1 == dword_620305EC )
    {
      for ( result = (_DWORD *)v1[1]; *(_DWORD *)this == *result; result = (_DWORD *)result[1] )
        *(_DWORD *)this = result;
      *(_DWORD *)this = result;
    }
    else
    {
      for ( result = (_DWORD *)v3[2]; result != (_DWORD *)dword_620305EC; result = (_DWORD *)result[2] )
        v3 = result;
      *(_DWORD *)this = v3;
    }
  }
  else
  {
    result = (_DWORD *)v1[2];
    *(_DWORD *)this = result;
  }
  return result;
}

/* ===== sub_620049D0 ===== */
/* 620049D0..62004A13  67 B */
_DWORD *__thiscall sub_620049D0(void *this)
{
  _DWORD *v1; // edx
  _DWORD *result; // eax

  v1 = *(_DWORD **)(*(_DWORD *)this + 8);
  if ( v1 == (_DWORD *)dword_620305E4 )
  {
    for ( result = *(_DWORD **)(*(_DWORD *)this + 4); *(_DWORD *)this == result[2]; result = (_DWORD *)result[1] )
      *(_DWORD *)this = result;
    if ( *(_DWORD **)(*(_DWORD *)this + 8) != result )
      *(_DWORD *)this = result;
  }
  else
  {
    for ( result = (_DWORD *)*v1; result != (_DWORD *)dword_620305E4; result = (_DWORD *)*result )
      v1 = result;
    *(_DWORD *)this = v1;
  }
  return result;
}

/* ===== sub_62004A20 ===== */
/* 62004A20..62004A63  67 B */
_DWORD *__thiscall sub_62004A20(void *this)
{
  _DWORD *v1; // edx
  _DWORD *result; // eax

  v1 = *(_DWORD **)(*(_DWORD *)this + 8);
  if ( v1 == (_DWORD *)dword_620305EC )
  {
    for ( result = *(_DWORD **)(*(_DWORD *)this + 4); *(_DWORD *)this == result[2]; result = (_DWORD *)result[1] )
      *(_DWORD *)this = result;
    if ( *(_DWORD **)(*(_DWORD *)this + 8) != result )
      *(_DWORD *)this = result;
  }
  else
  {
    for ( result = (_DWORD *)*v1; result != (_DWORD *)dword_620305EC; result = (_DWORD *)*result )
      v1 = result;
    *(_DWORD *)this = v1;
  }
  return result;
}

/* ===== sub_62004A70 ===== */
/* 62004A70..62004A87  23 B */
_DWORD *__cdecl sub_62004A70(_DWORD *a1, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a1;
  if ( a1 )
  {
    *a1 = *a2;
    a1[1] = a2[1];
  }
  return result;
}

/* ===== sub_62004A90 ===== */
/* 62004A90..62004AA8  24 B */
void __cdecl sub_62004A90(void *a1, const void *a2)
{
  if ( a1 )
    qmemcpy(a1, a2, 0x18u);
}

/* ===== sub_62004AB0 ===== */
/* 62004AB0..62004AC7  23 B */
_DWORD *__cdecl sub_62004AB0(_DWORD *a1, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a1;
  if ( a1 )
  {
    *a1 = *a2;
    a1[1] = a2[1];
  }
  return result;
}

/* ===== sub_62004AD0 ===== */
/* 62004AD0..62004AE8  24 B */
void __cdecl sub_62004AD0(void *a1, const void *a2)
{
  if ( a1 )
    qmemcpy(a1, a2, 0x18u);
}

/* ===== sub_62004AF0 ===== */
/* 62004AF0..62004B12  34 B */
int __thiscall sub_62004AF0(int this)
{
  int result; // eax

  sub_6200DC70(*(LPVOID *)(this + 4));
  result = 0;
  *(_DWORD *)(this + 4) = 0;
  *(_DWORD *)(this + 8) = 0;
  *(_DWORD *)(this + 12) = 0;
  return result;
}

/* ===== sub_62004B20 ===== */
/* 62004B20..62004CD0  432 B */
int __thiscall sub_62004B20(_DWORD *this, _DWORD *a2, _DWORD *a3)
{
  char *v5; // eax
  int v6; // edx
  int v7; // ebp
  unsigned int v8; // ecx
  int v9; // eax
  int v10; // eax
  int v11; // eax
  _DWORD *v12; // ebx
  _DWORD *k; // ebp
  int v14; // eax
  _DWORD *v16; // ecx
  _DWORD *j; // eax
  _DWORD *v18; // ecx
  _DWORD *i; // eax
  int v20; // edx
  _DWORD *v21; // eax
  int v22; // [esp+10h] [ebp-8h]
  int v23; // [esp+14h] [ebp-4h]
  int v24; // [esp+1Ch] [ebp+4h]

  v5 = (char *)this[2];
  v6 = this[1];
  v7 = ((int)a2 - v6) >> 3;
  v23 = v7;
  if ( (this[3] - (int)v5) >> 3 )
  {
    if ( (v5 - (char *)a2) >> 3 )
    {
      sub_62002DC0((_DWORD *)v5 - 2, v5, v5);
      v18 = (_DWORD *)this[2];
      for ( i = v18 - 2; i != a2; v18[1] = i[1] )
      {
        v20 = *(i - 2);
        i -= 2;
        v18 -= 2;
        *v18 = v20;
      }
      v21 = a2;
      do
      {
        *v21 = *a3;
        v21[1] = a3[1];
        v21 += 2;
      }
      while ( v21 != a2 + 2 );
    }
    else
    {
      sub_62002DC0(a2, v5, a2 + 2);
      sub_62004FD0(this[2], 1 - ((this[2] - (int)a2) >> 3), a3);
      v16 = (_DWORD *)this[2];
      for ( j = a2; j != v16; j += 2 )
      {
        *j = *a3;
        j[1] = a3[1];
      }
    }
    this[2] += 8;
    return this[1] + 8 * v7;
  }
  else
  {
    if ( !v6 || (v8 = (int)&v5[-v6] >> 3, v8 <= 1) )
      v8 = 1;
    if ( v6 )
      v9 = (int)&v5[-v6] >> 3;
    else
      v9 = 0;
    v10 = v8 + v9;
    v22 = v10;
    if ( v10 < 0 )
      v10 = 0;
    v11 = sub_6200DBE0(8 * v10);
    v12 = (_DWORD *)this[1];
    v24 = v11;
    for ( k = (_DWORD *)v11; v12 != a2; k += 2 )
    {
      sub_62004A70(k, v12);
      v12 += 2;
    }
    sub_62004A70(k, a3);
    sub_62002DC0(a2, (_DWORD *)this[2], k + 2);
    nullsub_1(this[1], this[2]);
    sub_6200DC70((LPVOID)this[1]);
    this[3] = v24 + 8 * v22;
    v14 = sub_62002980(this);
    this[1] = v24;
    this[2] = v24 + 8 * v14 + 8;
    return v24 + 8 * v23;
  }
}

/* ===== sub_62004CD0 ===== */
/* 62004CD0..62004FC6  758 B */
int __thiscall sub_62004CD0(_DWORD *this, char *a2, unsigned int a3, const void *a4)
{
  _DWORD *v4; // edi
  unsigned int v5; // ebp
  char *v6; // ebx
  int v7; // esi
  unsigned int v8; // ecx
  int v9; // edx
  unsigned int v10; // eax
  char *v11; // edx
  char *k; // eax
  char *v13; // eax
  unsigned int v14; // ebx
  char *v15; // esi
  char *v16; // ebx
  char *v17; // eax
  int v18; // eax
  int result; // eax
  int v20; // ecx
  char *v21; // esi
  int v22; // ecx
  char *v23; // eax
  char *v24; // edx
  char *v25; // ebx
  unsigned int j; // eax
  char *v27; // edx
  char *v28; // eax
  char *v29; // edi
  int v30; // ebp
  char *v31; // eax
  char *i; // edx
  char *v33; // edx
  char *v34; // eax
  void *v35; // edi
  int v37; // [esp+14h] [ebp-4h]
  unsigned int v38; // [esp+20h] [ebp+8h]
  int v39; // [esp+20h] [ebp+8h]
  char *v40; // [esp+24h] [ebp+Ch]

  v4 = this;
  v5 = a3;
  v6 = (char *)this[2];
  if ( (this[3] - (int)v6) / 24 >= a3 )
  {
    v21 = a2;
    result = 715827883 * (v6 - a2);
    if ( (v6 - a2) / 24 >= a3 )
    {
      if ( a3 )
      {
        v30 = 24 * a3;
        v31 = &v6[-24 * a3];
        for ( i = (char *)this[2]; v31 != v6; i += 24 )
        {
          if ( i )
          {
            qmemcpy(i, v31, 0x18u);
            v21 = a2;
            v4 = this;
          }
          v31 += 24;
        }
        v33 = (char *)v4[2];
        v34 = &v33[-v30];
        if ( v21 != &v33[-v30] )
        {
          do
          {
            v34 -= 24;
            v33 -= 24;
            qmemcpy(v33, v34, 0x18u);
          }
          while ( v34 != a2 );
          v4 = this;
          v21 = a2;
        }
        result = (int)v21;
        if ( v21 != &v21[v30] )
        {
          do
          {
            v35 = (void *)result;
            result += 24;
            qmemcpy(v35, a4, 0x18u);
          }
          while ( (char *)result != &v21[v30] );
          v4 = this;
        }
        v4[2] += v30;
      }
    }
    else
    {
      v22 = 24 * a3;
      v39 = 24 * a3;
      v23 = &a2[24 * v5];
      if ( a2 != v6 )
      {
        v24 = &v23[-v22];
        do
        {
          if ( v23 )
          {
            qmemcpy(v23, v24, 0x18u);
            v21 = a2;
            v4 = this;
          }
          v24 += 24;
          v23 += 24;
        }
        while ( v24 != v6 );
      }
      v25 = (char *)v4[2];
      for ( j = v5 - (v25 - v21) / 24; j; --j )
      {
        if ( v25 )
        {
          qmemcpy(v25, a4, 0x18u);
          v21 = a2;
          v4 = this;
        }
        v25 += 24;
      }
      v27 = (char *)v4[2];
      v28 = v21;
      if ( v21 != v27 )
      {
        do
        {
          v29 = v28;
          v28 += 24;
          qmemcpy(v29, a4, 0x18u);
        }
        while ( v28 != v27 );
        v4 = this;
      }
      result = v39 + v4[2];
      v4[2] = result;
    }
  }
  else
  {
    v7 = this[1];
    if ( !v7 || (v8 = (int)&v6[-v7] / 24, a3 >= v8) )
      v8 = a3;
    if ( v7 )
      v9 = (int)&v6[-v7] / 24;
    else
      v9 = 0;
    v10 = v9 + v8;
    v38 = v9 + v8;
    if ( (int)(v9 + v8) < 0 )
      v10 = 0;
    v37 = sub_6200DBE0(24 * v10);
    v11 = (char *)v37;
    for ( k = (char *)v4[1]; k != a2; v11 += 24 )
    {
      if ( v11 )
      {
        qmemcpy(v11, k, 0x18u);
        v4 = this;
      }
      k += 24;
    }
    v13 = v11;
    if ( v5 )
    {
      v14 = v5;
      do
      {
        if ( v13 )
        {
          qmemcpy(v13, a4, 0x18u);
          v4 = this;
        }
        v13 += 24;
        --v14;
      }
      while ( v14 );
    }
    v15 = (char *)v4[2];
    v40 = v15;
    v16 = &v11[24 * v5];
    if ( a2 != v15 )
    {
      v17 = a2;
      do
      {
        if ( v16 )
        {
          qmemcpy(v16, v17, 0x18u);
          v4 = this;
          v15 = v40;
        }
        v17 += 24;
        v16 += 24;
      }
      while ( v17 != v15 );
    }
    sub_6200DC70((LPVOID)v4[1]);
    v4[3] = v37 + 24 * v38;
    v18 = v4[1];
    if ( v18 )
    {
      v20 = v4[2];
      v4[1] = v37;
      v5 += (v20 - v18) / 24;
    }
    else
    {
      v4[1] = v37;
    }
    result = v37 + 24 * v5;
    v4[2] = result;
  }
  return result;
}

/* ===== sub_62004FD0 ===== */
/* 62004FD0..62004FFB  43 B */
_DWORD *__stdcall sub_62004FD0(_DWORD *a1, _DWORD *a2, _DWORD *a3)
{
  _DWORD *result; // eax
  _DWORD *v4; // edx

  result = a2;
  if ( a2 )
  {
    v4 = a2;
    result = a1;
    do
    {
      if ( result )
      {
        *result = *a3;
        result[1] = a3[1];
      }
      result += 2;
      v4 = (_DWORD *)((char *)v4 - 1);
    }
    while ( v4 );
  }
  return result;
}

/* ===== sub_62005000 ===== */
/* 62005000..620050C9  201 B */
_DWORD *__cdecl sub_62005000(_DWORD *a1, int a2, int a3, unsigned int *a4)
{
  int v4; // ebx
  int v5; // edi
  unsigned int v6; // ebp
  unsigned int v7; // ecx
  int v8; // esi
  _DWORD *result; // eax
  int v10; // ebp
  int v11; // ecx
  int v12; // eax
  int v13; // esi
  int v14; // ecx
  int v15; // eax
  unsigned int v16; // [esp+1Ch] [ebp+Ch]

  v4 = a2;
  v5 = (a3 - a2) >> 3;
  if ( v5 <= 0 )
  {
LABEL_8:
    result = a1;
    *a1 = v4;
    a1[1] = v4;
    return result;
  }
  v6 = *a4;
  v16 = *a4;
  while ( 1 )
  {
    v7 = *(_DWORD *)(v4 + 8 * (v5 / 2));
    v8 = v4 + 8 * (v5 / 2);
    if ( v6 <= v7 )
      break;
    v4 = v8 + 8;
    v5 += -1 - v5 / 2;
LABEL_7:
    if ( v5 <= 0 )
      goto LABEL_8;
  }
  if ( v6 < v7 )
  {
    v5 /= 2;
    goto LABEL_7;
  }
  v10 = v4;
  v11 = (8 * (v5 / 2)) >> 3;
  while ( v11 > 0 )
  {
    v12 = v11 / 2;
    if ( *(_DWORD *)(v10 + 8 * (v11 / 2)) >= v16 )
    {
      v11 /= 2;
    }
    else
    {
      v10 += 8 * v12 + 8;
      v11 += -1 - v12;
    }
  }
  v13 = v8 + 8;
  v14 = (v4 + 8 * v5 - v13) >> 3;
  while ( v14 > 0 )
  {
    v15 = v14 / 2;
    if ( v16 < *(_DWORD *)(v13 + 8 * (v14 / 2)) )
    {
      v14 /= 2;
    }
    else
    {
      v13 += 8 * v15 + 8;
      v14 += -1 - v15;
    }
  }
  result = a1;
  a1[1] = v13;
  *a1 = v10;
  return result;
}

/* ===== sub_620050D0 ===== */
/* 620050D0..6200523F  367 B */
_DWORD *__cdecl sub_620050D0(_DWORD *a1, _QWORD *a2, int a3, unsigned __int64 *a4)
{
  _QWORD *v4; // ebx
  int v5; // edi
  unsigned int v6; // edx
  unsigned int v7; // esi
  _QWORD *v8; // ecx
  _QWORD *v9; // ebp
  int v10; // esi
  unsigned __int64 *v11; // edx
  _QWORD *v12; // esi
  int v13; // ecx
  _DWORD *result; // eax
  unsigned __int64 v15; // [esp+10h] [ebp-8h]
  _QWORD *v16; // [esp+24h] [ebp+Ch]

  v4 = a2;
  v5 = (a3 - (int)a2) / 24;
  if ( v5 <= 0 )
  {
LABEL_20:
    result = a1;
    *a1 = v4;
    a1[1] = v4;
    return result;
  }
  v15 = *a4;
  while ( 1 )
  {
    v6 = HIDWORD(v4[3 * (v5 / 2)]);
    v7 = v4[3 * (v5 / 2)];
    v8 = &v4[3 * (v5 / 2)];
    if ( __PAIR64__(v6, v7) >= v15 )
      break;
    v4 = v8 + 3;
    v5 += -1 - v5 / 2;
LABEL_7:
    if ( v5 <= 0 )
      goto LABEL_20;
  }
  if ( v15 < __PAIR64__(v6, v7) )
  {
    v5 /= 2;
    goto LABEL_7;
  }
  v9 = v4;
  v16 = v4;
  v10 = 24 * (v5 / 2) / 24;
  while ( v10 > 0 )
  {
    v11 = &v9[3 * (v10 / 2)];
    if ( *v11 >= v15 )
    {
      v9 = v16;
      v10 /= 2;
    }
    else
    {
      v9 = v11 + 3;
      v16 = v11 + 3;
      v10 += -1 - v10 / 2;
    }
  }
  v12 = v8 + 3;
  v13 = (24 * v5 - (24 * (v5 / 2) + 24)) / 24;
  while ( v13 > 0 )
  {
    if ( v15 < v12[3 * (v13 / 2)] )
    {
      v13 /= 2;
    }
    else
    {
      v12 += 3 * (v13 / 2) + 3;
      v13 += -1 - v13 / 2;
    }
  }
  result = a1;
  a1[1] = v12;
  *a1 = v9;
  return result;
}

/* ===== ?MakeFileID@AdmIpfRead@@YAKPBD@Z ===== */
/* 62005240..620052B0  112 B */
int __cdecl AdmIpfRead::MakeFileID(LPCSTR lpString)
{
  int v1; // esi
  unsigned int v2; // edx
  int v3; // edi
  int v4; // esi
  CHAR *i; // ecx
  int v6; // eax
  CHAR String1[260]; // [esp+8h] [ebp-104h] BYREF

  v1 = lstrlenA(lpString) + 1;
  lstrcpynA(String1, lpString, v1);
  CharLowerBuffA(String1, v1);
  v2 = 0;
  v3 = 0;
  v4 = v1 - 1;
  for ( i = String1; v4; --v4 )
  {
    v6 = *i;
    v3 += v6;
    v2 = v6 + (v2 << 8);
    ++i;
    if ( (v2 & 0xFF800000) != 0 )
      v2 %= 0xFFF9D7u;
  }
  return v2 | (v3 << 24);
}

/* ===== sub_620052B0 ===== */
/* 620052B0..6200542A  378 B */
int __thiscall sub_620052B0(int this, LPCSTR lpFileName)
{
  CHAR *FileA; // eax
  CHAR *v4; // edi
  int v6; // ecx
  DWORD v7; // ebp
  unsigned int v8; // edx
  int v9; // edx
  int v10; // edi
  DWORD NumberOfBytesRead; // [esp+8h] [ebp-28h] BYREF
  CHAR *v12; // [esp+Ch] [ebp-24h]
  int Buffer; // [esp+10h] [ebp-20h] BYREF
  unsigned int v14; // [esp+14h] [ebp-1Ch]
  char v15[12]; // [esp+18h] [ebp-18h] BYREF
  int v16; // [esp+2Ch] [ebp-4h]
  LPCSTR lpFileNamea; // [esp+34h] [ebp+4h]

  FileA = (CHAR *)CreateFileA(lpFileName, 0x80000000, 1u, 0, 3u, 0x8000000u, 0);
  v4 = FileA;
  lpFileNamea = FileA;
  v12 = FileA;
  v16 = 0;
  if ( FileA == (CHAR *)-1 )
    return 1091633411;
  ReadFile(FileA, &Buffer, 8u, &NumberOfBytesRead, 0);
  if ( Buffer == 541478985 )
  {
    v6 = *(_DWORD *)(this + 4);
    v7 = 12 * v14;
    if ( v6 )
      v8 = (*(_DWORD *)(this + 8) - v6) / 12;
    else
      v8 = 0;
    if ( v8 >= v14 )
    {
      if ( v6 )
      {
        if ( v14 < (*(_DWORD *)(this + 8) - v6) / 12 )
        {
          v10 = sub_6200A080(*(_DWORD *)(this + 8), *(_DWORD *)(this + 8), v7 + v6);
          nullsub_2(v10, *(_DWORD *)(this + 8));
          *(_DWORD *)(this + 8) = v10;
        }
        v4 = (CHAR *)lpFileNamea;
      }
    }
    else
    {
      if ( v6 )
        v9 = (*(_DWORD *)(this + 8) - v6) / 12;
      else
        v9 = 0;
      sub_62007AE0(*(_DWORD *)(this + 8), v14 - v9, v15);
    }
    ReadFile(v4, *(LPVOID *)(this + 4), v7, &NumberOfBytesRead, 0);
    CloseHandle(v4);
    return 0;
  }
  else
  {
    CloseHandle(v4);
    return 1091633414;
  }
}

/* ===== sub_62005440 ===== */
/* 62005440..62005567  295 B */
LPCSTR __thiscall sub_62005440(_DWORD *this, const CHAR *lpString)
{
  unsigned int FileID; // eax
  const CHAR *v4; // ecx
  int v5; // edi
  unsigned int *v6; // ebx
  LPCSTR v8; // ebp
  int v9; // esi
  unsigned int *v10; // edx
  _DWORD *v11; // esi
  int v12; // ecx
  LPCSTR lpStringa; // [esp+18h] [ebp+4h]

  FileID = AdmIpfRead::MakeFileID(lpString);
  v4 = (const CHAR *)this[1];
  v5 = (this[2] - (int)v4) / 12;
  if ( v5 <= 0 )
    return 0;
  while ( 1 )
  {
    v6 = (unsigned int *)&v4[12 * (v5 / 2)];
    if ( FileID <= *v6 )
      break;
    v4 = (const CHAR *)(v6 + 3);
    v5 += -1 - v5 / 2;
LABEL_6:
    if ( v5 <= 0 )
      return 0;
  }
  if ( FileID < *v6 )
  {
    v5 /= 2;
    goto LABEL_6;
  }
  v8 = v4;
  lpStringa = v4;
  v9 = 12 * (v5 / 2) / 12;
  while ( v9 > 0 )
  {
    v10 = (unsigned int *)&v8[12 * (v9 / 2)];
    if ( *v10 >= FileID )
    {
      v8 = lpStringa;
      v9 /= 2;
    }
    else
    {
      v8 = (LPCSTR)(v10 + 3);
      lpStringa = (LPCSTR)(v10 + 3);
      v9 += -1 - v9 / 2;
    }
  }
  v11 = v6 + 3;
  v12 = (12 * v5 - (12 * (v5 / 2) + 12)) / 12;
  while ( v12 > 0 )
  {
    if ( FileID < v11[3 * (v12 / 2)] )
    {
      v12 /= 2;
    }
    else
    {
      v11 += 3 * (v12 / 2) + 3;
      v12 += -1 - v12 / 2;
    }
  }
  return v11 != (_DWORD *)v8 ? v8 : 0;
}

/* ===== sub_62005570 ===== */
/* 62005570..620056A2  306 B */
void __thiscall sub_62005570(int this)
{
  _DWORD *v2; // ebx
  _DWORD *v3; // eax
  int v4; // edi
  _DWORD *v5; // edi
  int v6; // ecx
  _DWORD *v7; // eax
  _DWORD *v8; // eax
  _DWORD *v9; // ebx
  void *v10; // esi
  _DWORD *i; // [esp+10h] [ebp-1Ch] BYREF
  int v12; // [esp+14h] [ebp-18h] BYREF
  char v13[4]; // [esp+18h] [ebp-14h] BYREF
  char v14[4]; // [esp+1Ch] [ebp-10h] BYREF
  int v15; // [esp+28h] [ebp-4h]

  v12 = this;
  v2 = *(_DWORD **)(this + 4);
  v15 = 0;
  v3 = (_DWORD *)*v2;
  for ( i = (_DWORD *)*v2; i != v2; v3 = i )
  {
    v4 = v3[3];
    if ( v4 )
    {
      CMem::~CMem((CMem *)(v4 + 8));
      sub_6200DC70((LPVOID)v4);
    }
    sub_62009E60(&i);
  }
  v5 = *(_DWORD **)(this + 4);
  v6 = *(_DWORD *)(this + 12);
  v15 = -1;
  v7 = (_DWORD *)*v5;
  i = (_DWORD *)*v5;
  if ( v6 )
  {
    sub_62009170(v5[1]);
    *(_DWORD *)(*(_DWORD *)(this + 4) + 4) = dword_6203061C;
    v8 = *(_DWORD **)(this + 4);
    *(_DWORD *)(this + 12) = 0;
    *v8 = v8;
    *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = *(_DWORD *)(this + 4);
    sub_62007E20(v13);
  }
  else if ( v7 != v5 )
  {
    do
    {
      v9 = v7;
      sub_62009E60(&i);
      sub_62007E30(v14, v9);
      v7 = i;
    }
    while ( i != v5 );
  }
  sub_6200DC70(*(LPVOID *)(this + 4));
  *(_DWORD *)(this + 4) = 0;
  *(_DWORD *)(this + 12) = 0;
  v10 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&v12);
  if ( !--dword_62030618 )
  {
    v10 = (void *)dword_6203061C;
    dword_6203061C = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&v12);
  if ( v10 )
    sub_6200DC70(v10);
}

/* ===== sub_620056B0 ===== */
/* 620056B0..6200579A  234 B */
void __thiscall sub_620056B0(int this)
{
  _DWORD *v2; // edi
  int v3; // ecx
  _DWORD *v4; // eax
  void *i; // ebx
  int v6; // eax
  _DWORD *v7; // edi
  _DWORD *v8; // eax
  _DWORD *v9; // ebx
  void *v10; // esi
  _DWORD *v11; // [esp+10h] [ebp-Ch] BYREF
  char v12[4]; // [esp+14h] [ebp-8h] BYREF
  char v13[4]; // [esp+18h] [ebp-4h] BYREF

  v2 = *(_DWORD **)(this + 4);
  v3 = *(_DWORD *)(this + 12);
  v4 = (_DWORD *)*v2;
  v11 = (_DWORD *)*v2;
  if ( v3 )
  {
    v6 = dword_6203061C;
    v7 = (_DWORD *)v2[1];
    for ( i = v7; v7 != (_DWORD *)dword_6203061C; i = v7 )
    {
      sub_62009170(v7[2]);
      v7 = (_DWORD *)*v7;
      sub_6200DC70(i);
      v6 = dword_6203061C;
    }
    *(_DWORD *)(*(_DWORD *)(this + 4) + 4) = v6;
    v8 = *(_DWORD **)(this + 4);
    *(_DWORD *)(this + 12) = 0;
    *v8 = v8;
    *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = *(_DWORD *)(this + 4);
    sub_62007E20(v12);
  }
  else if ( v4 != v2 )
  {
    do
    {
      v9 = v4;
      sub_62009E60(&v11);
      sub_62007E30(v13, v9);
      v4 = v11;
    }
    while ( v11 != v2 );
  }
  sub_6200DC70(*(LPVOID *)(this + 4));
  *(_DWORD *)(this + 4) = 0;
  *(_DWORD *)(this + 12) = 0;
  v10 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&v11);
  if ( !--dword_62030618 )
  {
    v10 = (void *)dword_6203061C;
    dword_6203061C = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&v11);
  if ( v10 )
    sub_6200DC70(v10);
}

/* ===== sub_620057A0 ===== */
/* 620057A0..620058E3  323 B */
unsigned int __thiscall sub_620057A0(int this)
{
  int v2; // eax
  int v3; // esi
  unsigned int v4; // ecx
  _DWORD *v5; // edx
  _DWORD *v6; // esi
  _DWORD *v7; // edi
  bool v8; // al
  unsigned int v10; // [esp+8h] [ebp-1Ch] BYREF
  int v11; // [esp+Ch] [ebp-18h] BYREF
  char v12[4]; // [esp+10h] [ebp-14h] BYREF
  char v13[4]; // [esp+14h] [ebp-10h] BYREF
  int v14; // [esp+20h] [ebp-4h]

  v2 = sub_6200DBE0(0x28u);
  v3 = v2;
  v11 = v2;
  v14 = 0;
  if ( v2 )
  {
    CMem::CMem((CMem *)(v2 + 8));
    v4 = v3;
  }
  else
  {
    v4 = 0;
  }
  v14 = -1;
  v10 = v4;
  if ( !v4 )
    return 0;
  v5 = *(_DWORD **)(this + 4);
  v6 = (_DWORD *)v5[1];
  v7 = v5;
  v8 = 1;
  while ( v6 != (_DWORD *)dword_6203061C )
  {
    v7 = v6;
    v8 = v4 < v6[3];
    if ( v4 >= v6[3] )
      v6 = (_DWORD *)v6[2];
    else
      v6 = (_DWORD *)*v6;
  }
  if ( *(_BYTE *)(this + 8) )
    goto LABEL_11;
  v11 = (int)v7;
  if ( v8 )
  {
    if ( v7 == (_DWORD *)*v5 )
    {
LABEL_11:
      sub_620091B0(v12, v6, v7, &v10);
      return v10;
    }
    sub_62009CC0(&v11);
  }
  if ( *(_DWORD *)(v11 + 12) < v10 )
    sub_620091B0(v13, v6, v7, &v10);
  return v10;
}

/* ===== sub_620058F0 ===== */
/* 620058F0..62005958  104 B */
int __thiscall sub_620058F0(_DWORD *this, void *a2)
{
  int v3; // eax
  int v4; // ecx
  int *v5; // eax
  int result; // eax
  void *v7; // esi
  int v8; // [esp+4h] [ebp-8h] BYREF
  int v9; // [esp+8h] [ebp-4h] BYREF

  v3 = sub_62009C90(&a2);
  v4 = this[1];
  v8 = v3;
  if ( v3 == v4 || (unsigned int)a2 < *(_DWORD *)(v3 + 12) )
  {
    v9 = v4;
    v5 = &v9;
  }
  else
  {
    v5 = &v8;
  }
  result = *v5;
  if ( result != v4 )
  {
    result = sub_62007E30(&v9, result);
    v7 = a2;
    if ( a2 )
    {
      sub_62005960();
      return sub_6200DC70(v7);
    }
  }
  return result;
}

/* ===== sub_62005960 ===== */
/* 62005960..62005968  8 B */
void __thiscall sub_62005960(int this)
{
  CMem::~CMem((CMem *)(this + 8));
}

/* ===== sub_62005970 ===== */
/* 62005970..620059BE  78 B */
int __thiscall sub_62005970(_DWORD *this, unsigned int a2)
{
  int v3; // ecx
  int v4; // eax

  v3 = sub_62009C90(&a2);
  v4 = this[1];
  if ( v3 == v4 || a2 < *(_DWORD *)(v3 + 12) )
    return 0;
  else
    return v3 != v4 ? a2 : 0;
}

/* ===== sub_620059C0 ===== */
/* 620059C0..620059D6  22 B */
HANDLE __thiscall sub_620059C0(HANDLE *this)
{
  HANDLE result; // eax

  result = this[1];
  if ( result != (HANDLE)-1 )
    result = (HANDLE)CloseHandle(this[1]);
  --dword_62030614;
  return result;
}

/* ===== sub_620059E0 ===== */
/* 620059E0..62005A17  55 B */
int __thiscall sub_620059E0(_DWORD *this, LPCSTR lpFileName)
{
  HANDLE FileA; // eax

  FileA = CreateFileA(lpFileName, 0x80000000, 1u, 0, 3u, 0x10000000u, 0);
  if ( FileA == (HANDLE)-1 )
    return 1091633667;
  this[1] = FileA;
  return 0;
}

/* ===== sub_62005A20 ===== */
/* 62005A20..62005A4D  45 B */
int __thiscall sub_62005A20(_DWORD *this, _DWORD *a2)
{
  int v2; // edx

  v2 = *(_DWORD *)(a2[8] + 4);
  a2[7] = 0;
  *a2 = 0;
  a2[1] = v2 & 0xFFFFFFF;
  a2[9] = this;
  ++*this;
  return 0;
}

/* ===== sub_62005A50 ===== */
/* 62005A50..62005A77  39 B */
int __thiscall sub_62005A50(_DWORD *this, _DWORD *a2)
{
  a2[1] = 0;
  a2[7] = 0;
  *a2 = 0;
  a2[9] = 0;
  CMem::Free((CMem *)(a2 + 2));
  --*this;
  return 0;
}

/* ===== sub_62005A80 ===== */
/* 62005A80..62005B96  278 B */
_DWORD *__thiscall sub_62005A80(_DWORD *this)
{
  _DWORD *v2; // eax
  int v3; // ecx
  int v4; // eax
  _DWORD *v5; // edi
  void *v6; // ebp
  int v7; // edi
  _DWORD *v8; // eax
  char v10; // [esp+13h] [ebp-15h]
  _BYTE v11[4]; // [esp+14h] [ebp-14h] BYREF
  _DWORD *v12; // [esp+18h] [ebp-10h]
  int v13; // [esp+24h] [ebp-4h]

  v12 = this;
  *(_BYTE *)this = v10;
  v2 = (_DWORD *)sub_6200DBE0(0x3Cu);
  this[1] = v2;
  v3 = 15;
  do
  {
    if ( v2 )
      *v2 = 0;
    ++v2;
    --v3;
  }
  while ( v3 );
  v4 = this[1] + 60;
  this[2] = v4;
  this[3] = v4;
  v13 = 0;
  *((_BYTE *)this + 16) = v10;
  this[5] = 0;
  this[6] = 0;
  this[7] = 0;
  LOBYTE(v13) = 1;
  *((_BYTE *)this + 32) = v10;
  *((_BYTE *)this + 33) = v10;
  *((_BYTE *)this + 40) = 0;
  v5 = (_DWORD *)sub_6200DBE0(0x14u);
  v6 = v5;
  v5[1] = 0;
  v5[4] = 1;
  std::_Lockit::_Lockit((std::_Lockit *)v11);
  if ( !dword_6203061C )
  {
    dword_6203061C = (int)v5;
    *v5 = 0;
    v6 = 0;
    *(_DWORD *)(dword_6203061C + 8) = 0;
  }
  ++dword_62030618;
  std::_Lockit::~_Lockit((std::_Lockit *)v11);
  if ( v6 )
    sub_6200DC70(v6);
  v7 = dword_6203061C;
  v8 = (_DWORD *)sub_6200DBE0(0x14u);
  v8[1] = v7;
  v8[4] = 0;
  this[9] = v8;
  this[11] = 0;
  *v8 = v8;
  *(_DWORD *)(this[9] + 8) = this[9];
  return this;
}

/* ===== sub_62005BA0 ===== */
/* 62005BA0..62005C83  227 B */
int __thiscall sub_62005BA0(_DWORD *this)
{
  _DWORD *v2; // edi
  _DWORD *v3; // eax
  HANDLE **v4; // edi
  HANDLE **j; // ebx
  HANDLE *v6; // ebp
  int v7; // eax
  _BYTE *v8; // ecx
  char v9; // al
  int result; // eax
  _DWORD *i; // [esp+8h] [ebp-14h] BYREF
  LPVOID v12; // [esp+Ch] [ebp-10h]
  int v13; // [esp+18h] [ebp-4h]

  v12 = this;
  v2 = (_DWORD *)this[9];
  v13 = 2;
  v3 = (_DWORD *)*v2;
  for ( i = (_DWORD *)*v2; i != v2; v3 = i )
  {
    sub_62005A50(*(_DWORD **)(v3[3] + 36), (_DWORD *)v3[3]);
    sub_62009E60(&i);
  }
  v4 = (HANDLE **)this[1];
  for ( j = (HANDLE **)this[2]; v4 != j; ++v4 )
  {
    v6 = *v4;
    if ( *v4 )
    {
      sub_620059C0(*v4);
      sub_6200DC70(v6);
    }
  }
  LOBYTE(v13) = 1;
  sub_62005570((int)(this + 8));
  v7 = this[5];
  if ( v7 )
  {
    v8 = (_BYTE *)(v7 - 1);
    v9 = *(_BYTE *)(v7 - 1);
    if ( !v9 || v9 == -1 )
      sub_6200DC70(v8);
    else
      *v8 = v9 - 1;
  }
  this[5] = 0;
  this[6] = 0;
  this[7] = 0;
  v12 = (LPVOID)this[1];
  result = sub_6200DC70(v12);
  this[1] = 0;
  this[2] = 0;
  this[3] = 0;
  return result;
}

/* ===== sub_62005C90 ===== */
/* 62005C90..62005E5B  459 B */
int __thiscall sub_62005C90(char *this, const char *a2)
{
  char *v3; // ebp
  _BYTE *v4; // eax
  unsigned int v5; // kr08_4
  int v6; // ebx
  char v8; // [esp+10h] [ebp-1Ch] BYREF
  int v9; // [esp+14h] [ebp-18h]
  int v10; // [esp+18h] [ebp-14h]
  int v11; // [esp+1Ch] [ebp-10h]
  int v12; // [esp+28h] [ebp-4h]

  v8 = (char)a2;
  v9 = 0;
  v10 = 0;
  v11 = 0;
  sub_62008FC0(a2, strlen(a2));
  v12 = 0;
  v3 = this + 16;
  if ( v3 == &v8 )
  {
    sub_62007820(0, -1);
    sub_62007820(0, 0);
  }
  else if ( (unsigned __int8)sub_62007960(0, 1) )
  {
    v4 = (_BYTE *)*((_DWORD *)v3 + 1);
    *((_DWORD *)v3 + 2) = 0;
    *v4 = 0;
  }
  v5 = strlen(aP02d) + 1;
  if ( -1 - *((_DWORD *)v3 + 2) <= v5 - 1 )
    std::_Xlen();
  if ( v5 != 1 )
  {
    v6 = v5 - 1 + *((_DWORD *)v3 + 2);
    if ( (unsigned __int8)sub_62007960(v6, 0) )
    {
      qmemcpy((void *)(*((_DWORD *)v3 + 2) + *((_DWORD *)v3 + 1)), aP02d, v5 - 1);
      std::string::_Eos(v6);
    }
  }
  v12 = -1;
  std::string::_Tidy(1);
  return 0;
}

/* ===== sub_62005E60 ===== */
/* 62005E60..62005F46  230 B */
int __thiscall sub_62005E60(_DWORD *this, int a2, _DWORD *a3)
{
  int v4; // ebx
  _DWORD **v5; // edi
  _DWORD *v6; // ebx
  _DWORD *v7; // esi
  int v8; // edi
  int result; // eax
  _DWORD *v10; // eax
  const CHAR *v11; // eax
  CHAR FileName[260]; // [esp+10h] [ebp-104h] BYREF

  v4 = *(_DWORD *)(a2 + 4) >> 28;
  v5 = (_DWORD **)(this[1] + 4 * v4);
  if ( *v5 )
  {
    v6 = this + 8;
    v7 = (_DWORD *)sub_620057A0((int)(this + 8));
    v7[8] = a2;
    *a3 = v7;
    v8 = sub_62005A20(*v5, v7);
    if ( v8 )
    {
      sub_620058F0(v6, v7);
      result = v8;
      *a3 = 0;
    }
    else
    {
      return 0;
    }
  }
  else
  {
    v10 = (_DWORD *)sub_6200DBE0(8u);
    if ( v10 )
    {
      *v10 = 0;
      v10[1] = -1;
      ++dword_62030614;
    }
    else
    {
      v10 = 0;
    }
    *v5 = v10;
    v11 = (const CHAR *)this[5];
    if ( !v11 )
      v11 = (const CHAR *)&dword_62026280;
    wsprintfA(FileName, v11, v4);
    sub_620059E0(*v5, FileName);
    return sub_62005E60(a2, a3);
  }
  return result;
}

/* ===== sub_62005F50 ===== */
/* 62005F50..62005FBC  108 B */
int __thiscall sub_62005F50(_DWORD *this, void *a2)
{
  _DWORD *v3; // edi
  _DWORD *v4; // eax
  HANDLE **v5; // esi
  HANDLE *v6; // edi

  v3 = this + 8;
  v4 = (_DWORD *)sub_62005970(this + 8, (unsigned int)a2);
  if ( !v4 )
    return -234881025;
  v5 = (HANDLE **)(this[1] + 4 * (*(_DWORD *)(v4[8] + 4) >> 28));
  sub_62005A50(*v5, v4);
  sub_620058F0(v3, a2);
  v6 = *v5;
  if ( !**v5 )
  {
    if ( v6 )
    {
      sub_620059C0(*v5);
      sub_6200DC70(v6);
      *v5 = 0;
    }
  }
  return 0;
}

/* ===== sub_62005FC0 ===== */
/* 62005FC0..62006031  113 B */
int __thiscall sub_62005FC0(_DWORD *this, DWORD NumberOfBytesRead, unsigned int *a3)
{
  _DWORD *v3; // esi
  void *v5; // ebx
  unsigned int v6; // edi
  void *v7; // eax

  v3 = (_DWORD *)sub_62005970(this + 8, NumberOfBytesRead);
  if ( !v3 )
    return 0;
  if ( (*v3)++ == 0 )
  {
    v5 = *(void **)(v3[9] + 4);
    v6 = *(_DWORD *)(v3[8] + 8);
    SetFilePointer(v5, v3[1], 0, 0);
    v3[7] = 0;
    v7 = CMem::Alloc((CMem *)(v3 + 2), v6);
    ReadFile(v5, v7, v6, &NumberOfBytesRead, 0);
    *a3 = v6;
  }
  return v3[5];
}

/* ===== sub_62006040 ===== */
/* 62006040..62006063  35 B */
void __thiscall sub_62006040(_DWORD *this, unsigned int a2)
{
  _DWORD *v2; // eax

  v2 = (_DWORD *)sub_62005970(this + 8, a2);
  if ( v2 )
  {
    if ( (*v2)-- == 1 )
      CMem::Free((CMem *)(v2 + 2));
  }
}

/* ===== sub_62006070 ===== */
/* 62006070..620060E3  115 B */
int __thiscall sub_62006070(
        _DWORD *this,
        unsigned int a2,
        LPVOID lpBuffer,
        DWORD nNumberOfBytesToRead,
        LPDWORD lpNumberOfBytesRead)
{
  _DWORD *v5; // eax
  _DWORD *v6; // esi
  DWORD v7; // ebp
  void *v8; // edi
  int v9; // ecx
  DWORD v10; // eax

  v5 = (_DWORD *)sub_62005970(this + 8, a2);
  v6 = v5;
  if ( !v5 )
    return -234881025;
  v7 = nNumberOfBytesToRead;
  v8 = *(void **)(v5[9] + 4);
  v9 = v5[7];
  v10 = *(_DWORD *)(v5[8] + 8) - v9;
  if ( nNumberOfBytesToRead >= v10 )
    v7 = v10;
  SetFilePointer(v8, v9 + v6[1], 0, 0);
  ReadFile(v8, lpBuffer, v7, lpNumberOfBytesRead, 0);
  v6[7] += *lpNumberOfBytesRead;
  return 0;
}

/* ===== sub_620060F0 ===== */
/* 620060F0..62006159  105 B */
int __thiscall sub_620060F0(_DWORD *this, unsigned int a2, unsigned int a3, int a4)
{
  int v4; // eax
  unsigned int v6; // ecx

  v4 = sub_62005970(this + 8, a2);
  if ( !v4 )
    return -234881025;
  if ( a4 )
  {
    if ( a4 == 1 )
    {
      v6 = *(_DWORD *)(v4 + 28) + a3;
    }
    else
    {
      if ( a4 != 2 )
        return -250543103;
      v6 = *(_DWORD *)(*(_DWORD *)(v4 + 32) + 8) - a3;
    }
  }
  else
  {
    v6 = a3;
  }
  if ( v6 > *(_DWORD *)(*(_DWORD *)(v4 + 32) + 8) )
    return -250543102;
  *(_DWORD *)(v4 + 28) = v6;
  return 0;
}

/* ===== ??0CIpfRead@@QAE@PBD@Z ===== */
/* 62006160..620061F7  151 B */
CIpfRead *__thiscall CIpfRead::CIpfRead(CIpfRead *this, const char *a2)
{
  *((_DWORD *)this + 1) = 0;
  *((_DWORD *)this + 2) = 0;
  *((_DWORD *)this + 3) = 0;
  *(_DWORD *)this = &CIpfRead::`vftable';
  if ( !InterlockedIncrement(&CIpfRead::ms_ref) )
  {
    InterlockedIncrement(&CIpfRead::ms_ref);
    InitializeCriticalSection(&CIpfRead::ms_cs);
  }
  EnterCriticalSection(&CIpfRead::ms_cs);
  if ( a2 )
    CIpfRead::OpenIPF(this, a2);
  LeaveCriticalSection(&CIpfRead::ms_cs);
  return this;
}

/* ===== sub_62006220 ===== */
/* 62006220..62006274  84 B */
CIpfRead *__thiscall sub_62006220(CIpfRead *this, char a2)
{
  if ( (a2 & 2) != 0 )
  {
    `eh vector destructor iterator'(
      this,
      0x10u,
      *((_DWORD *)this - 1),
      (void (__thiscall *)(void *))CIpfRead::~CIpfRead);
    if ( (a2 & 1) != 0 )
      sub_6200DC70((char *)this - 4);
    return (CIpfRead *)((char *)this - 4);
  }
  else
  {
    CIpfRead::~CIpfRead(this);
    if ( (a2 & 1) != 0 )
      sub_6200DC70(this);
    return this;
  }
}

/* ===== ??1CIpfRead@@UAE@XZ ===== */
/* 62006280..620062FF  127 B */
void __thiscall CIpfRead::~CIpfRead(CIpfRead *this)
{
  *(_DWORD *)this = &CIpfRead::`vftable';
  EnterCriticalSection(&CIpfRead::ms_cs);
  CIpfRead::CloseIPF(this);
  LeaveCriticalSection(&CIpfRead::ms_cs);
  if ( !InterlockedDecrement(&CIpfRead::ms_ref) )
  {
    InterlockedDecrement(&CIpfRead::ms_ref);
    DeleteCriticalSection(&CIpfRead::ms_cs);
  }
}

/* ===== ?OpenIPF@CIpfRead@@QAEHPBD@Z ===== */
/* 62006300..620063FC  252 B */
int __thiscall CIpfRead::OpenIPF(char **this, const char *lpFileName)
{
  int v3; // eax
  _DWORD *v4; // eax
  char *v5; // eax
  int v6; // ecx
  int v7; // eax

  EnterCriticalSection(&CIpfRead::ms_cs);
  if ( this[2] || this[3] )
    CIpfRead::CloseIPF((CIpfRead *)this);
  v3 = sub_6200DBE0(0x10u);
  if ( v3 )
  {
    *(_DWORD *)(v3 + 4) = 0;
    *(_BYTE *)v3 = (_BYTE)lpFileName;
    *(_DWORD *)(v3 + 8) = 0;
    *(_DWORD *)(v3 + 12) = 0;
  }
  else
  {
    v3 = 0;
  }
  this[2] = (char *)v3;
  v4 = (_DWORD *)sub_6200DBE0(0x30u);
  if ( v4 )
    v5 = (char *)sub_62005A80(v4);
  else
    v5 = 0;
  v6 = (int)this[2];
  this[3] = v5;
  v7 = sub_620052B0(v6, lpFileName);
  if ( v7 || (v7 = sub_62005C90(this[3], lpFileName)) != 0 )
  {
    this[1] = (char *)v7;
    LeaveCriticalSection(&CIpfRead::ms_cs);
    return 0;
  }
  else
  {
    LeaveCriticalSection(&CIpfRead::ms_cs);
    return 1;
  }
}

/* ===== ?CloseIPF@CIpfRead@@QAEHXZ ===== */
/* 62006400..62006499  153 B */
int __thiscall CIpfRead::CloseIPF(CIpfRead *this)
{
  _DWORD *v2; // esi
  int v3; // esi

  EnterCriticalSection(&CIpfRead::ms_cs);
  v2 = (_DWORD *)*((_DWORD *)this + 3);
  if ( v2 )
  {
    sub_62005BA0(v2);
    sub_6200DC70(v2);
    *((_DWORD *)this + 3) = 0;
  }
  v3 = *((_DWORD *)this + 2);
  if ( v3 )
  {
    sub_6200DC70(*(LPVOID *)(v3 + 4));
    *(_DWORD *)(v3 + 4) = 0;
    *(_DWORD *)(v3 + 8) = 0;
    *(_DWORD *)(v3 + 12) = 0;
    sub_6200DC70((LPVOID)v3);
    *((_DWORD *)this + 2) = 0;
  }
  LeaveCriticalSection(&CIpfRead::ms_cs);
  return 1;
}

/* ===== ?OpenInternalFile@CIpfRead@@QAEPAUtagInternalFile@AdmIpfRead@@PBD@Z ===== */
/* 620064A0..62006547  167 B */
struct AdmIpfRead::tagInternalFile *__thiscall CIpfRead::OpenInternalFile(CIpfRead *this, const char *a2)
{
  LPCSTR v3; // eax
  const char *v4; // esi

  EnterCriticalSection(&CIpfRead::ms_cs);
  v3 = sub_62005440(*((_DWORD **)this + 2), a2);
  if ( v3 )
  {
    a2 = 0;
    *((_DWORD *)this + 1) = sub_62005E60(*((_DWORD **)this + 3), (int)v3, &a2);
    v4 = a2;
    LeaveCriticalSection(&CIpfRead::ms_cs);
    return (struct AdmIpfRead::tagInternalFile *)v4;
  }
  else
  {
    *((_DWORD *)this + 1) = -234881025;
    LeaveCriticalSection(&CIpfRead::ms_cs);
    return 0;
  }
}

/* ===== ?CloseInternalFile@CIpfRead@@QAEHPAUtagInternalFile@AdmIpfRead@@@Z ===== */
/* 62006550..620065BC  108 B */
BOOL __thiscall CIpfRead::CloseInternalFile(CIpfRead *this, struct AdmIpfRead::tagInternalFile *a2)
{
  int v3; // edi

  EnterCriticalSection(&CIpfRead::ms_cs);
  v3 = sub_62005F50(*((_DWORD **)this + 3), a2);
  *((_DWORD *)this + 1) = v3;
  LeaveCriticalSection(&CIpfRead::ms_cs);
  return v3 == 0;
}

/* ===== ?LockInternalFile@CIpfRead@@QAEPAXPAUtagInternalFile@AdmIpfRead@@PAH@Z ===== */
/* 620065C0..62006627  103 B */
int __thiscall CIpfRead::LockInternalFile(CIpfRead *this, DWORD NumberOfBytesRead, int *a3)
{
  int v4; // esi

  EnterCriticalSection(&CIpfRead::ms_cs);
  v4 = sub_62005FC0(*((_DWORD **)this + 3), NumberOfBytesRead, (unsigned int *)a3);
  LeaveCriticalSection(&CIpfRead::ms_cs);
  return v4;
}

/* ===== ?UnlockInternalFile@CIpfRead@@QAEXPAUtagInternalFile@AdmIpfRead@@@Z ===== */
/* 62006630..6200668E  94 B */
void __thiscall CIpfRead::UnlockInternalFile(CIpfRead *this, struct AdmIpfRead::tagInternalFile *a2)
{
  EnterCriticalSection(&CIpfRead::ms_cs);
  sub_62006040(*((_DWORD **)this + 3), (unsigned int)a2);
  LeaveCriticalSection(&CIpfRead::ms_cs);
}

/* ===== ?ReadInternalFile@CIpfRead@@QAEHPAUtagInternalFile@AdmIpfRead@@PAXKPAK@Z ===== */
/* 62006690..6200670B  123 B */
BOOL __thiscall CIpfRead::ReadInternalFile(
        CIpfRead *this,
        struct AdmIpfRead::tagInternalFile *a2,
        void *lpBuffer,
        DWORD nNumberOfBytesToRead,
        unsigned int *lpNumberOfBytesRead)
{
  int v6; // edi

  EnterCriticalSection(&CIpfRead::ms_cs);
  v6 = sub_62006070(*((_DWORD **)this + 3), (unsigned int)a2, lpBuffer, nNumberOfBytesToRead, lpNumberOfBytesRead);
  *((_DWORD *)this + 1) = v6;
  LeaveCriticalSection(&CIpfRead::ms_cs);
  return v6 == 0;
}

/* ===== ?SetInternalFilePointer@CIpfRead@@QAEHPAUtagInternalFile@AdmIpfRead@@HH@Z ===== */
/* 62006710..62006786  118 B */
BOOL __thiscall CIpfRead::SetInternalFilePointer(
        CIpfRead *this,
        struct AdmIpfRead::tagInternalFile *a2,
        unsigned int a3,
        int a4)
{
  int v5; // edi

  EnterCriticalSection(&CIpfRead::ms_cs);
  v5 = sub_620060F0(*((_DWORD **)this + 3), (unsigned int)a2, a3, a4);
  *((_DWORD *)this + 1) = v5;
  LeaveCriticalSection(&CIpfRead::ms_cs);
  return v5 == 0;
}

/* ===== ?GetInternalFileSize@CIpfRead@@QAEKPAUtagInternalFile@AdmIpfRead@@@Z ===== */
/* 62006790..620067CE  62 B */
unsigned int __thiscall CIpfRead::GetInternalFileSize(CIpfRead *this, struct AdmIpfRead::tagInternalFile *a2)
{
  int v2; // esi

  EnterCriticalSection(&CIpfRead::ms_cs);
  if ( a2 )
  {
    v2 = *(_DWORD *)(*((_DWORD *)a2 + 8) + 8);
    LeaveCriticalSection(&CIpfRead::ms_cs);
    return v2;
  }
  else
  {
    LeaveCriticalSection(&CIpfRead::ms_cs);
    return 0;
  }
}

/* ===== ?GetInternalFilePointer@CIpfRead@@QAEJPAUtagInternalFile@AdmIpfRead@@@Z ===== */
/* 620067D0..6200680B  59 B */
int __thiscall CIpfRead::GetInternalFilePointer(CIpfRead *this, struct AdmIpfRead::tagInternalFile *a2)
{
  int v2; // esi

  EnterCriticalSection(&CIpfRead::ms_cs);
  if ( a2 )
  {
    v2 = *((_DWORD *)a2 + 7);
    LeaveCriticalSection(&CIpfRead::ms_cs);
    return v2;
  }
  else
  {
    LeaveCriticalSection(&CIpfRead::ms_cs);
    return 0;
  }
}

/* ===== ?EnumEntry@CIpfRead@@IAEPAUtagFileEntry@AdmIpfRead@@I@Z ===== */
/* 62006810..6200684C  60 B */
struct AdmIpfRead::tagFileEntry *__thiscall CIpfRead::EnumEntry(CIpfRead *this, unsigned int a2)
{
  int v2; // eax
  int v3; // esi

  v2 = *((_DWORD *)this + 2);
  if ( v2 && (v3 = *(_DWORD *)(v2 + 4)) != 0 && a2 < (*(_DWORD *)(v2 + 8) - v3) / 12 )
    return (struct AdmIpfRead::tagFileEntry *)(v3 + 12 * a2);
  else
    return 0;
}

/* ===== ?GetNumFileEntry@CIpfRead@@IAEIXZ ===== */
/* 62006850..62006879  41 B */
int __thiscall CIpfRead::GetNumFileEntry(CIpfRead *this)
{
  int v1; // eax
  int v2; // edx

  v1 = *((_DWORD *)this + 2);
  if ( v1 && (v2 = *(_DWORD *)(v1 + 4)) != 0 )
    return (*(_DWORD *)(v1 + 8) - v2) / 12;
  else
    return 0;
}

/* ===== ?InstallIPFProc@@YAHXZ ===== */
/* 62006880..620068D4  84 B */
BOOL __cdecl InstallIPFProc()
{
  BOOL result; // eax

  result = 1;
  if ( !InterlockedIncrement(&Addend) )
  {
    InterlockedIncrement(&Addend);
    if ( !mmioInstallIOProcA(0x20465049u, pIOProc, 0x10010000u)
      || !mmioInstallIOProcA(0x204B4150u, pIOProc, 0x10010000u) )
    {
      return 0;
    }
  }
  return result;
}

/* ===== ?UnInstallIPFProc@@YAXXZ ===== */
/* 620068E0..62006A9D  445 B */
void __cdecl UnInstallIPFProc()
{
  int v0; // esi
  int v1; // ecx
  _DWORD *v2; // edi
  _DWORD *v3; // eax
  CIpfRead *v4; // esi
  int v5; // esi
  void *v6; // edi
  char v7; // [esp+12h] [ebp-16h] BYREF
  char v8; // [esp+13h] [ebp-15h] BYREF
  _DWORD *v9; // [esp+14h] [ebp-14h] BYREF
  CIpfRead *v10; // [esp+18h] [ebp-10h] BYREF
  int v11; // [esp+24h] [ebp-4h]

  if ( !InterlockedDecrement(&Addend) )
  {
    InterlockedDecrement(&Addend);
    if ( InterlockedIncrement(&dword_6202B2C4) )
    {
      v1 = dword_62030628;
    }
    else
    {
      InterlockedIncrement(&dword_6202B2C4);
      v0 = sub_6200DBE0(0x10u);
      v9 = (_DWORD *)v0;
      v1 = 0;
      v11 = 0;
      if ( v0 )
      {
        sub_6200A3A0(&v8, 0, &v7);
        v1 = v0;
      }
      dword_62030628 = v1;
    }
    v2 = *(_DWORD **)(v1 + 4);
    v11 = 1;
    v3 = (_DWORD *)*v2;
    v9 = (_DWORD *)*v2;
    if ( v9 != v2 )
    {
      do
      {
        v10 = (CIpfRead *)v3[4];
        v4 = v10;
        if ( v10 )
        {
          LOBYTE(v11) = 2;
          sub_62007740((char *)v10 + 16);
          LOBYTE(v11) = 1;
          CIpfRead::~CIpfRead(v4);
          sub_6200DC70(v4);
        }
        sub_62008F70(&v9);
        v3 = v9;
      }
      while ( v9 != v2 );
      v1 = dword_62030628;
    }
    sub_62009870(&v10, **(_DWORD **)(v1 + 4), *(_DWORD *)(v1 + 4));
    mmioInstallIOProcA(0x20465049u, 0, 0x20000u);
    mmioInstallIOProcA(0x204B4150u, 0, 0x20000u);
    v11 = -1;
    if ( !InterlockedDecrement(&dword_6202B2C4) )
    {
      InterlockedDecrement(&dword_6202B2C4);
      v5 = dword_62030628;
      if ( dword_62030628 )
      {
        sub_62009870(&v10, **(_DWORD **)(dword_62030628 + 4), *(_DWORD *)(dword_62030628 + 4));
        sub_6200DC70(*(LPVOID *)(v5 + 4));
        *(_DWORD *)(v5 + 4) = 0;
        *(_DWORD *)(v5 + 12) = 0;
        v6 = 0;
        std::_Lockit::_Lockit((std::_Lockit *)&v9);
        if ( !--dword_62030624 )
        {
          v6 = (void *)dword_62030620;
          dword_62030620 = 0;
        }
        std::_Lockit::~_Lockit((std::_Lockit *)&v9);
        if ( v6 )
          sub_6200DC70(v6);
        sub_6200DC70((LPVOID)v5);
      }
      dword_62030628 = 0;
    }
  }
}

/* ===== pIOProc ===== */
/* 62006AA0..62006B61  193 B */
LRESULT __stdcall pIOProc(LPSTR lpmmioinfo, UINT uMsg, LPARAM lParam1, LPARAM lParam2)
{
  if ( (byte_62030610 & 1) == 0 )
  {
    byte_62030610 |= 1u;
    sub_62009F00(byte_620305F1);
    atexit(sub_620074C0);
  }
  if ( uMsg <= 3 )
  {
    switch ( uMsg )
    {
      case 3u:
        return sub_62006B70(lpmmioinfo, lParam1);
      case 0u:
        return sub_62007330((unsigned int)lpmmioinfo, (void *)lParam1, lParam2);
      case 2u:
        return sub_62007410(lpmmioinfo, lParam1, lParam2);
    }
    return 0;
  }
  if ( uMsg == 4 )
    return sub_62006F60(lpmmioinfo);
  if ( uMsg != 32769 )
    return 0;
  return sub_62007280(lpmmioinfo, (CMem *)lParam1);
}

/* ===== sub_62006B70 ===== */
/* 62006B70..62006F52  994 B */
int __cdecl sub_62006B70(_DWORD *a1, const CHAR *lpString)
{
  const char *v2; // ebx
  int v3; // ecx
  unsigned int v4; // eax
  int v5; // eax
  CIpfRead *v6; // esi
  CIpfRead *v7; // esi
  CIpfRead *v8; // eax
  CIpfRead *v9; // edi
  char **v10; // ecx
  CIpfRead *v11; // edi
  struct AdmIpfRead::tagInternalFile *v12; // eax
  void *v13; // esi
  unsigned __int8 *v15; // ebp
  struct AdmIpfRead::tagInternalFile *v16; // eax
  CMem *v17; // eax
  struct CMem *v18; // ebx
  struct CMem *v19; // eax
  struct AdmIpfRead::tagInternalFile *v20; // edx
  void *v21; // esi
  struct AdmIpfRead::tagInternalFile *v22; // [esp+10h] [ebp-BCh] BYREF
  int v23; // [esp+14h] [ebp-B8h]
  struct CMem *v24; // [esp+18h] [ebp-B4h]
  int v25; // [esp+1Ch] [ebp-B0h] BYREF
  CIpfRead *v26; // [esp+20h] [ebp-ACh] BYREF
  char v27; // [esp+24h] [ebp-A8h]
  char v28; // [esp+28h] [ebp-A4h] BYREF
  char v29; // [esp+29h] [ebp-A3h] BYREF
  char v30; // [esp+2Ah] [ebp-A2h] BYREF
  char v31; // [esp+2Bh] [ebp-A1h] BYREF
  int v32; // [esp+2Ch] [ebp-A0h] BYREF
  int v33; // [esp+30h] [ebp-9Ch] BYREF
  const char *v34; // [esp+34h] [ebp-98h]
  _DWORD v35[2]; // [esp+38h] [ebp-94h] BYREF
  CHAR String[128]; // [esp+40h] [ebp-8Ch] BYREF
  int v37; // [esp+C8h] [ebp-4h]

  v2 = (const char *)sub_62007500(String, 128, lpString);
  v34 = v2;
  if ( !v2 )
    return 259;
  if ( InterlockedIncrement(&dword_6202B2C4) )
  {
    v3 = dword_62030628;
  }
  else
  {
    InterlockedIncrement(&dword_6202B2C4);
    v32 = sub_6200DBE0(0x10u);
    v37 = 0;
    if ( v32 )
    {
      v3 = sub_6200A210(&v31, &v29);
      dword_62030628 = v3;
    }
    else
    {
      v3 = 0;
      dword_62030628 = 0;
    }
  }
  v4 = *(_DWORD *)(v3 + 12);
  v37 = 1;
  if ( v4 >= 0x10 )
  {
    v5 = **(_DWORD **)(v3 + 4);
    v25 = v5;
    if ( v5 != *(_DWORD *)(v3 + 4) )
    {
      do
      {
        v6 = *(CIpfRead **)(v5 + 16);
        if ( *((_DWORD *)v6 + 8) )
        {
          sub_62008F70(&v25);
          v5 = v25;
        }
        else
        {
          v26 = *(CIpfRead **)(v5 + 16);
          if ( v6 )
          {
            LOBYTE(v37) = 2;
            sub_62007740((char *)v6 + 16);
            LOBYTE(v37) = 1;
            CIpfRead::~CIpfRead(v6);
            sub_6200DC70(v6);
            v5 = v25;
          }
          sub_62008B00(&v32, v5);
          v5 = v32;
          v25 = v32;
        }
      }
      while ( v5 != *(_DWORD *)(dword_62030628 + 4) );
      v2 = v34;
    }
  }
  v35[0] = AdmIpfRead::MakeFileID(String);
  v35[1] = 0;
  sub_620088C0(&v26, v35);
  v7 = v26;
  if ( v27 )
  {
    v8 = (CIpfRead *)sub_6200DBE0(0x24u);
    v9 = v8;
    v26 = v8;
    LOBYTE(v37) = 3;
    if ( v8 )
    {
      CIpfRead::CIpfRead(v8, 0);
      LOBYTE(v37) = 4;
      sub_62008230(&v28, 0, &v30);
      *((_DWORD *)v9 + 8) = 0;
      v10 = (char **)v9;
    }
    else
    {
      v10 = 0;
    }
    LOBYTE(v37) = 1;
    *((_DWORD *)v7 + 4) = v10;
    if ( !CIpfRead::OpenIPF(v10, String) )
    {
      v26 = (CIpfRead *)*((_DWORD *)v7 + 4);
      v11 = v26;
      if ( v26 )
      {
        LOBYTE(v37) = 5;
        sub_62007740((char *)v26 + 16);
        LOBYTE(v37) = 1;
        CIpfRead::~CIpfRead(v11);
        sub_6200DC70(v11);
      }
      sub_62008B00(&v26, v7);
      goto LABEL_25;
    }
  }
  v22 = 0;
  v23 = 0;
  v24 = 0;
  v12 = CIpfRead::OpenInternalFile(*((CIpfRead **)v7 + 4), v2);
  v22 = v12;
  if ( !v12 )
  {
LABEL_25:
    v37 = -1;
    if ( !InterlockedDecrement(&dword_6202B2C4) )
    {
      InterlockedDecrement(&dword_6202B2C4);
      v13 = (void *)dword_62030628;
      if ( dword_62030628 )
      {
        sub_6200A2C0(dword_62030628);
        sub_6200DC70(v13);
      }
      dword_62030628 = 0;
    }
    return 259;
  }
  v33 = 0;
  v15 = (unsigned __int8 *)CIpfRead::LockInternalFile(*((CIpfRead **)v7 + 4), (DWORD)v12, &v33);
  if ( v15 )
  {
    v16 = v22;
    a1[11] = *((_DWORD *)v22 + 7);
    if ( *v15 == 90 )
    {
      v17 = (CMem *)sub_6200DBE0(0x18u);
      v18 = v17;
      v26 = v17;
      LOBYTE(v37) = 6;
      if ( v17 )
      {
        CMem::CMem(v17);
        v19 = v18;
      }
      else
      {
        v19 = 0;
      }
      LOBYTE(v37) = 1;
      v24 = v19;
      if ( v19 )
      {
        ZUncompressMem2CMem(v15, *(_DWORD *)(*((_DWORD *)v22 + 8) + 8), v19);
        *((_DWORD *)v24 + 5) = 0;
        CIpfRead::UnlockInternalFile(*((CIpfRead **)v7 + 4), v22);
        v20 = v22;
        v23 = a1[17];
        a1[11] = 0;
        CIpfRead::CloseInternalFile(*((CIpfRead **)v7 + 4), v20);
        v22 = 0;
        goto LABEL_39;
      }
      v16 = v22;
    }
    CIpfRead::UnlockInternalFile(*((CIpfRead **)v7 + 4), v16);
  }
LABEL_39:
  v23 = a1[17];
  ++*(_DWORD *)(*((_DWORD *)v7 + 4) + 32);
  sub_62008260(&v26, &v22);
  a1[12] = *((_DWORD *)v7 + 3);
  v37 = -1;
  if ( !InterlockedDecrement(&dword_6202B2C4) )
  {
    InterlockedDecrement(&dword_6202B2C4);
    v21 = (void *)dword_62030628;
    if ( dword_62030628 )
    {
      sub_6200A2C0(dword_62030628);
      sub_6200DC70(v21);
    }
    dword_62030628 = 0;
  }
  return 0;
}

/* ===== sub_62006F60 ===== */
/* 62006F60..62006FF3  147 B */
int __cdecl sub_62006F60(int a1)
{
  int v1; // esi
  CIpfRead **v2; // ebx
  void *v3; // edi
  int v5; // [esp+0h] [ebp-8h] BYREF
  _BYTE v6[4]; // [esp+4h] [ebp-4h] BYREF

  if ( !sub_62007000(*(_DWORD *)(a1 + 48), *(_DWORD *)(a1 + 68), &v5, &a1) )
    return -1;
  v1 = a1 + 12;
  v2 = (CIpfRead **)(v5 + 16);
  v3 = *(void **)(a1 + 20);
  if ( v3 )
  {
    CMem::~CMem(*(CMem **)(a1 + 20));
    sub_6200DC70(v3);
    *(_DWORD *)(v1 + 8) = 0;
  }
  else
  {
    CIpfRead::CloseInternalFile(*v2, *(struct AdmIpfRead::tagInternalFile **)v1);
    *(_DWORD *)v1 = 0;
  }
  --*((_DWORD *)*v2 + 8);
  sub_620084B0(v6, a1);
  return 0;
}

/* ===== sub_62007000 ===== */
/* 62007000..6200726C  620 B */
int __cdecl sub_62007000(char a1, int *a2, int *a3, int **a4)
{
  int v4; // esi
  int v5; // edi
  int v6; // esi
  int *v7; // esi
  int **v8; // eax
  int *v9; // ecx
  int v10; // esi
  void *v11; // edi
  int v13; // esi
  _DWORD *v14; // eax
  void *v15; // edi
  int v16; // [esp-4h] [ebp-34h]
  char v17; // [esp+Eh] [ebp-22h] BYREF
  char v18; // [esp+Fh] [ebp-21h] BYREF
  int v19; // [esp+10h] [ebp-20h] BYREF
  char v20[4]; // [esp+14h] [ebp-1Ch] BYREF
  int v21; // [esp+18h] [ebp-18h] BYREF
  int *v22; // [esp+1Ch] [ebp-14h]
  int v23; // [esp+20h] [ebp-10h]
  int v24; // [esp+2Ch] [ebp-4h]

  if ( !InterlockedIncrement(&dword_6202B2C4) )
  {
    InterlockedIncrement(&dword_6202B2C4);
    v4 = sub_6200DBE0(0x10u);
    v19 = v4;
    v24 = 0;
    if ( v4 )
      sub_6200A3A0(&v18, 0, &v17);
    else
      v4 = 0;
    dword_62030628 = v4;
  }
  v24 = 1;
  sub_62008F00(&v19, &a1);
  v5 = v19;
  *a3 = v19;
  if ( v5 == *(_DWORD *)(dword_62030628 + 4) )
    goto LABEL_21;
  v21 = 0;
  v23 = 0;
  v22 = a2;
  v6 = *(_DWORD *)(v5 + 16) + 16;
  sub_62009420(&a3, &v21);
  v7 = *(int **)(v6 + 4);
  if ( a3 == v7 || (unsigned int)v22 < a3[4] )
  {
    a2 = v7;
    v8 = &a2;
  }
  else
  {
    v8 = &a3;
  }
  v9 = *v8;
  *a4 = *v8;
  if ( v9 == *(int **)(*(_DWORD *)(v5 + 16) + 20) )
  {
LABEL_21:
    v24 = -1;
    if ( !InterlockedDecrement(&dword_6202B2C4) )
    {
      InterlockedDecrement(&dword_6202B2C4);
      v13 = dword_62030628;
      if ( dword_62030628 )
      {
        v16 = *(_DWORD *)(dword_62030628 + 4);
        v14 = (_DWORD *)sub_620088B0(&v19);
        sub_62009870(v20, *v14, v16);
        sub_6200DC70(*(LPVOID *)(v13 + 4));
        *(_DWORD *)(v13 + 4) = 0;
        *(_DWORD *)(v13 + 12) = 0;
        v15 = 0;
        std::_Lockit::_Lockit((std::_Lockit *)&a2);
        if ( !--dword_62030624 )
        {
          v15 = (void *)dword_62030620;
          dword_62030620 = 0;
        }
        std::_Lockit::~_Lockit((std::_Lockit *)&a2);
        if ( v15 )
          sub_6200DC70(v15);
        sub_6200DC70((LPVOID)v13);
      }
      dword_62030628 = 0;
    }
    return 0;
  }
  else
  {
    v24 = -1;
    if ( !InterlockedDecrement(&dword_6202B2C4) )
    {
      InterlockedDecrement(&dword_6202B2C4);
      v10 = dword_62030628;
      if ( dword_62030628 )
      {
        sub_62009870(&a4, **(_DWORD **)(dword_62030628 + 4), *(_DWORD *)(dword_62030628 + 4));
        sub_6200DC70(*(LPVOID *)(v10 + 4));
        *(_DWORD *)(v10 + 4) = 0;
        *(_DWORD *)(v10 + 12) = 0;
        v11 = 0;
        std::_Lockit::_Lockit((std::_Lockit *)&a3);
        if ( !--dword_62030624 )
        {
          v11 = (void *)dword_62030620;
          dword_62030620 = 0;
        }
        std::_Lockit::~_Lockit((std::_Lockit *)&a3);
        if ( v11 )
          sub_6200DC70(v11);
        sub_6200DC70((LPVOID)v10);
      }
      dword_62030628 = 0;
    }
    return 1;
  }
}

/* ===== j_??1CMem@@UAE@XZ ===== */
/* 62007270..62007275  5 B */
// attributes: thunk
void __thiscall CMem::~CMem(CMem *this)
{
  ??1CMem@@UAE@XZ(this);
}

/* ===== sub_62007280 ===== */
/* 62007280..62007326  166 B */
CMem *__cdecl sub_62007280(int a1, CMem *a2)
{
  int v2; // ebp
  CMem *v3; // esi
  int v5; // esi
  CMem *v6; // ebx
  CIpfRead **v7; // edi
  DWORD v8; // eax
  void *v9; // ebx
  BOOL InternalFile; // eax
  CMem *v11; // ecx
  int v12; // [esp+8h] [ebp-4h] BYREF

  v2 = a1;
  if ( !sub_62007000(*(_DWORD *)(a1 + 48), *(int **)(a1 + 68), &v12, (int **)&a1) )
    return 0;
  if ( *(_DWORD *)(a1 + 20) )
  {
    v3 = a2;
    CMem::operator=(a2, *(_DWORD *)(a1 + 20));
    return (CMem *)*((_DWORD *)v3 + 4);
  }
  else
  {
    v5 = *(_DWORD *)(a1 + 12);
    v6 = a2;
    v7 = (CIpfRead **)(v12 + 16);
    CMem::Alloc(a2, *(_DWORD *)(*(_DWORD *)(v5 + 32) + 8));
    CIpfRead::SetInternalFilePointer(*v7, (struct AdmIpfRead::tagInternalFile *)v5, 0, 0);
    v8 = *((_DWORD *)v6 + 4);
    v9 = (void *)*((_DWORD *)v6 + 3);
    a2 = 0;
    InternalFile = CIpfRead::ReadInternalFile(
                     *v7,
                     (struct AdmIpfRead::tagInternalFile *)v5,
                     v9,
                     v8,
                     (unsigned int *)&a2);
    v11 = a2;
    *(_DWORD *)(v2 + 44) = *(_DWORD *)(v5 + 28);
    return InternalFile ? v11 : 0;
  }
}

/* ===== sub_62007330 ===== */
/* 62007330..62007405  213 B */
unsigned int __cdecl sub_62007330(unsigned int a1, void *lpBuffer, int nNumberOfBytesToRead)
{
  unsigned int v3; // ebx
  _DWORD *v4; // eax
  int v5; // esi
  unsigned int v7; // edx
  unsigned int v8; // ecx
  int v9; // esi
  BOOL v10; // eax
  int *v11; // [esp+8h] [ebp-8h] BYREF
  int v12; // [esp+Ch] [ebp-4h] BYREF

  v3 = a1;
  if ( !sub_62007000(*(_DWORD *)(a1 + 48), *(int **)(a1 + 68), &v12, &v11) )
    return -1;
  v4 = (_DWORD *)v11[5];
  if ( v4 )
  {
    v5 = v4[5];
    if ( v4[4] - v5 > 0 )
    {
      v7 = nNumberOfBytesToRead;
      if ( v4[4] - v5 < nNumberOfBytesToRead )
        v7 = v4[4] - v5;
      qmemcpy(lpBuffer, (const void *)(v4[5] + v4[3]), v7);
      v8 = v7 + v4[5];
      v4[5] = v8;
      *(_DWORD *)(v3 + 44) = v8;
      return v4[5];
    }
    else
    {
      return 0;
    }
  }
  else
  {
    v9 = v11[3];
    a1 = 0;
    v10 = CIpfRead::ReadInternalFile(
            *(CIpfRead **)(v12 + 16),
            (struct AdmIpfRead::tagInternalFile *)v9,
            lpBuffer,
            nNumberOfBytesToRead,
            &a1);
    *(_DWORD *)(v3 + 44) = *(_DWORD *)(v9 + 28);
    if ( v10 )
      return a1;
    else
      return -1;
  }
}

/* ===== sub_62007410 ===== */
/* 62007410..620074B9  169 B */
int __cdecl sub_62007410(int a1, unsigned int a2, int a3)
{
  int v3; // ebx
  int v4; // ecx
  int result; // eax
  int v6; // esi
  CIpfRead **v7; // edi
  BOOL v8; // eax
  int v9; // [esp+4h] [ebp-4h] BYREF

  v3 = a1;
  if ( !sub_62007000(*(_DWORD *)(a1 + 48), *(int **)(a1 + 68), &v9, (int **)&a1) )
    return -1;
  v4 = *(_DWORD *)(a1 + 20);
  if ( v4 )
  {
    if ( a3 )
    {
      if ( a3 != 1 )
      {
        if ( a3 == 2 )
        {
          result = *(_DWORD *)(v4 + 16) - a2;
          goto LABEL_9;
        }
        return -1;
      }
      result = *(_DWORD *)(v4 + 20) + a2;
    }
    else
    {
      result = a2;
    }
LABEL_9:
    if ( *(_DWORD *)(v4 + 16) >= result )
    {
      *(_DWORD *)(v4 + 20) = result;
      *(_DWORD *)(v3 + 44) = result;
      return result;
    }
    return -1;
  }
  v6 = *(_DWORD *)(a1 + 12);
  v7 = (CIpfRead **)(v9 + 16);
  v8 = CIpfRead::SetInternalFilePointer(*(CIpfRead **)(v9 + 16), (struct AdmIpfRead::tagInternalFile *)v6, a2, a3);
  *(_DWORD *)(v3 + 44) = *(_DWORD *)(v6 + 28);
  if ( v8 )
    return CIpfRead::GetInternalFilePointer(*v7, (struct AdmIpfRead::tagInternalFile *)v6);
  else
    return -1;
}

/* ===== sub_620074C0 ===== */
/* 620074C0..620074FF  63 B */
void __cdecl sub_620074C0()
{
  void *v0; // esi

  if ( !InterlockedDecrement(&dword_6202B2C4) )
  {
    InterlockedDecrement(&dword_6202B2C4);
    v0 = (void *)dword_62030628;
    if ( dword_62030628 )
    {
      sub_6200A120(dword_62030628);
      sub_6200DC70(v0);
    }
    dword_62030628 = 0;
  }
}

/* ===== sub_62007500 ===== */
/* 62007500..62007546  70 B */
unsigned __int8 *__cdecl sub_62007500(LPSTR lpString1, unsigned int a2, LPCSTR lpString)
{
  unsigned int v3; // eax
  unsigned __int8 *v4; // eax

  if ( !lpString1 )
    return 0;
  if ( !lpString )
    return 0;
  v3 = lstrlenA(lpString) + 1;
  if ( a2 < v3 )
    return 0;
  lstrcpynA(lpString1, lpString, v3);
  v4 = _mbsrchr((const unsigned __int8 *)lpString1, 0x2Bu);
  if ( !v4 )
    return 0;
  *v4 = 0;
  return v4 + 1;
}

/* ===== ?LoadToCMem@@YAKPBDPAVCMem@@@Z ===== */
/* 62007550..620076B5  357 B */
unsigned int __cdecl LoadToCMem(LPSTR pszFileName, CMem *lParam1)
{
  HMMIO v2; // eax
  HMMIO v3; // esi
  LONG v5; // edi
  char *v6; // eax
  unsigned __int8 *v7; // ebp
  _BYTE v8[20]; // [esp+10h] [ebp-20h] BYREF
  int v9; // [esp+2Ch] [ebp-4h]

  v2 = mmioOpenA(pszFileName, 0, 0);
  v3 = v2;
  if ( !v2 )
    return 1091633407;
  v9 = 0;
  if ( !mmioSendMessage(v2, 0x8001u, (LPARAM)lParam1, 0) )
  {
    v5 = mmioSeek(v3, 0, 2);
    if ( v5 == -1 )
    {
      mmioClose(v3, 0);
      return 1091633406;
    }
    mmioSeek(v3, 0, 0);
    v6 = (char *)CMem::Alloc(lParam1, v5);
    v7 = (unsigned __int8 *)v6;
    if ( !v6 )
    {
      mmioClose(v3, 0);
      return 823197949;
    }
    if ( mmioRead(v3, v6, v5) == -1 )
    {
      mmioClose(v3, 0);
      return 1091633404;
    }
    if ( *v7 == 90 )
    {
      CMem::CMem((CMem *)v8);
      LOBYTE(v9) = 1;
      if ( !ZUncompressMem2CMem(v7, v5, (struct CMem *)v8) )
        CMem::operator=(lParam1, v8);
      LOBYTE(v9) = 0;
      CMem::~CMem((CMem *)v8);
    }
  }
  mmioClose(v3, 0);
  return 0;
}

/* ===== ??1?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@std@@QAE@XZ ===== */
/* 620076D0..6200770E  62 B */
char __thiscall std::string::~string(_DWORD *this)
{
  int v2; // eax
  _BYTE *v3; // ecx
  char v4; // al

  v2 = this[1];
  if ( v2 )
  {
    v3 = (_BYTE *)(v2 - 1);
    v4 = *(_BYTE *)(v2 - 1);
    if ( !v4 || v4 == -1 )
    {
      LOBYTE(v2) = sub_6200DC70(v3);
    }
    else
    {
      LOBYTE(v2) = v4 - 1;
      *v3 = v2;
    }
  }
  this[1] = 0;
  this[2] = 0;
  this[3] = 0;
  return v2;
}

/* ===== sub_62007740 ===== */
/* 62007740..6200781E  222 B */
void __thiscall sub_62007740(int this)
{
  _DWORD *v2; // edi
  int v3; // ecx
  _DWORD *v4; // eax
  void *i; // ebx
  int v6; // eax
  _DWORD *v7; // edi
  _DWORD *v8; // eax
  _DWORD *v9; // ebx
  void *v10; // esi
  _DWORD *v11; // [esp+10h] [ebp-8h] BYREF
  char v12[4]; // [esp+14h] [ebp-4h] BYREF

  v2 = *(_DWORD **)(this + 4);
  v3 = *(_DWORD *)(this + 12);
  v4 = (_DWORD *)*v2;
  v11 = (_DWORD *)*v2;
  if ( v3 )
  {
    v6 = dword_62030630;
    v7 = (_DWORD *)v2[1];
    for ( i = v7; v7 != (_DWORD *)dword_62030630; i = v7 )
    {
      sub_62009460(v7[2]);
      v7 = (_DWORD *)*v7;
      sub_6200DC70(i);
      v6 = dword_62030630;
    }
    *(_DWORD *)(*(_DWORD *)(this + 4) + 4) = v6;
    v8 = *(_DWORD **)(this + 4);
    *(_DWORD *)(this + 12) = 0;
    *v8 = v8;
    *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = *(_DWORD *)(this + 4);
  }
  else if ( v4 != v2 )
  {
    do
    {
      v9 = v4;
      sub_62009EB0(&v11);
      sub_620084B0(v12, v9);
      v4 = v11;
    }
    while ( v11 != v2 );
  }
  sub_6200DC70(*(LPVOID *)(this + 4));
  *(_DWORD *)(this + 4) = 0;
  *(_DWORD *)(this + 12) = 0;
  v10 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&v11);
  if ( !--dword_6203062C )
  {
    v10 = (void *)dword_62030630;
    dword_62030630 = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&v11);
  if ( v10 )
    sub_6200DC70(v10);
}

/* ===== sub_62007820 ===== */
/* 62007820..62007937  279 B */
int __thiscall sub_62007820(int this, unsigned int a2, unsigned int a3)
{
  char *v4; // esi
  char v5; // al
  const char *v6; // edi
  unsigned int v7; // ebx
  unsigned int v8; // edi
  unsigned int v9; // eax
  unsigned int v10; // esi
  _BYTE *v11; // ecx
  char v12; // al
  int result; // eax
  int v14; // ecx

  if ( *(_DWORD *)(this + 8) < a2 )
    std::_Xran();
  v4 = *(char **)(this + 4);
  if ( v4 )
  {
    v5 = *(v4 - 1);
    if ( v5 )
    {
      if ( v5 != -1 )
      {
        v6 = *(const char **)(this + 4);
        *(v4 - 1) = v5 - 1;
        *(_DWORD *)(this + 4) = 0;
        *(_DWORD *)(this + 8) = 0;
        *(_DWORD *)(this + 12) = 0;
        v7 = strlen(v6);
        if ( (unsigned __int8)sub_62007960(v7, 1) )
        {
          qmemcpy(*(void **)(this + 4), v4, v7);
          std::string::_Eos(v7);
        }
      }
    }
  }
  v8 = a3;
  v9 = *(_DWORD *)(this + 8) - a2;
  if ( v9 < a3 )
    v8 = *(_DWORD *)(this + 8) - a2;
  if ( !v8 )
    return this;
  memcpy((void *)(a2 + *(_DWORD *)(this + 4)), (const void *)(a2 + *(_DWORD *)(this + 4) + v8), v9 - v8);
  v10 = *(_DWORD *)(this + 8) - v8;
  if ( v10 > 0xFFFFFFFD )
    std::_Xlen();
  v11 = *(_BYTE **)(this + 4);
  if ( v11 )
  {
    v12 = *(v11 - 1);
    if ( v12 )
    {
      if ( v12 != -1 )
      {
        if ( !v10 )
        {
          *(v11 - 1) = v12 - 1;
          std::string::_Tidy(0);
          return this;
        }
        goto LABEL_22;
      }
    }
  }
  if ( v10 )
  {
    if ( *(_DWORD *)(this + 12) >= v10 )
    {
LABEL_23:
      v14 = *(_DWORD *)(this + 4);
      *(_DWORD *)(this + 8) = v10;
      *(_BYTE *)(v10 + v14) = 0;
      return this;
    }
LABEL_22:
    sub_62009060(*(_DWORD *)(this + 8) - v8);
    goto LABEL_23;
  }
  if ( v11 )
  {
    *(_DWORD *)(this + 8) = 0;
    result = this;
    *v11 = 0;
    return result;
  }
  return this;
}

/* ===== ?_Eos@?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@std@@AAEXI@Z ===== */
/* 62007940..62007951  17 B */
int __thiscall std::string::_Eos(_DWORD *this, int a2)
{
  int result; // eax

  result = a2;
  this[2] = a2;
  *(_BYTE *)(this[1] + a2) = 0;
  return result;
}

/* ===== sub_62007960 ===== */
/* 62007960..62007A7A  282 B */
char __thiscall sub_62007960(_DWORD *this, unsigned int a2, char a3)
{
  _BYTE *v4; // eax
  char v5; // cl
  _BYTE *v7; // ecx
  char v8; // al
  unsigned int v9; // ecx
  _BYTE *v10; // ecx
  char v11; // al

  if ( a2 > 0xFFFFFFFD )
    std::_Xlen();
  v4 = (_BYTE *)this[1];
  if ( v4 )
  {
    v5 = *(v4 - 1);
    if ( v5 )
    {
      if ( v5 != -1 )
      {
        if ( !a2 )
        {
          *(v4 - 1) = v5 - 1;
          this[1] = 0;
          this[2] = 0;
          this[3] = 0;
          return 0;
        }
        goto LABEL_29;
      }
    }
  }
  if ( a2 )
  {
    if ( !a3 )
    {
      if ( this[3] >= a2 )
        return 1;
LABEL_29:
      sub_62009060(a2);
      return 1;
    }
    v9 = this[3];
    if ( v9 <= 0x1F && v9 >= a2 )
      return 1;
    if ( v4 )
    {
      v10 = v4 - 1;
      v11 = *(v4 - 1);
      if ( v11 && v11 != -1 )
      {
        *v10 = v11 - 1;
        this[1] = 0;
        this[2] = 0;
        this[3] = 0;
        sub_62009060(a2);
        return 1;
      }
      sub_6200DC70(v10);
    }
    this[1] = 0;
    this[2] = 0;
    this[3] = 0;
    sub_62009060(a2);
    return 1;
  }
  else if ( a3 )
  {
    if ( v4 )
    {
      v7 = v4 - 1;
      v8 = *(v4 - 1);
      if ( v8 && v8 != -1 )
      {
        *v7 = v8 - 1;
        this[1] = 0;
        this[2] = 0;
        this[3] = 0;
        return 0;
      }
      sub_6200DC70(v7);
    }
    this[1] = 0;
    this[2] = 0;
    this[3] = 0;
    return 0;
  }
  else
  {
    if ( v4 )
    {
      this[2] = 0;
      *v4 = 0;
    }
    return 0;
  }
}

/* ===== ?_Tidy@?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@std@@AAEX_N@Z ===== */
/* 62007A80..62007AC8  72 B */
char __thiscall std::string::_Tidy(_DWORD *this, char a2)
{
  int v2; // eax
  _BYTE *v4; // ecx
  char v5; // al

  LOBYTE(v2) = a2;
  if ( a2 )
  {
    v2 = this[1];
    if ( v2 )
    {
      v4 = (_BYTE *)(v2 - 1);
      v5 = *(_BYTE *)(v2 - 1);
      if ( !v5 || v5 == -1 )
      {
        LOBYTE(v2) = sub_6200DC70(v4);
      }
      else
      {
        LOBYTE(v2) = v5 - 1;
        *v4 = v2;
      }
    }
  }
  this[1] = 0;
  this[2] = 0;
  this[3] = 0;
  return v2;
}

/* ===== sub_62007AE0 ===== */
/* 62007AE0..62007E10  816 B */
unsigned int __thiscall sub_62007AE0(_DWORD *this, char *a2, unsigned int a3, _DWORD *a4)
{
  _DWORD *v4; // ebx
  char *v5; // ecx
  unsigned int v6; // esi
  int v7; // edi
  unsigned int v8; // ebp
  int v9; // edx
  unsigned int v10; // eax
  _DWORD *v12; // edx
  char *k; // eax
  _DWORD *v14; // eax
  char *v15; // ebx
  _DWORD *v16; // edi
  char *v17; // eax
  unsigned int result; // eax
  int v19; // ecx
  int v20; // kr00_4
  int v22; // ebp
  char *v23; // edx
  char *v24; // eax
  char *v25; // ebx
  unsigned int j; // esi
  char *v27; // eax
  char *v28; // ecx
  char *v29; // edi
  int v30; // esi
  char *v31; // eax
  char *i; // edx
  _DWORD *v33; // ecx
  char *v34; // eax
  _DWORD *v35; // ebx
  _DWORD *v36; // [esp+10h] [ebp-8h]
  int v37; // [esp+14h] [ebp-4h]
  unsigned int v38; // [esp+1Ch] [ebp+4h]
  int v39; // [esp+1Ch] [ebp+4h]
  unsigned int v40; // [esp+20h] [ebp+8h]
  char *v41; // [esp+20h] [ebp+8h]

  v4 = this;
  v5 = (char *)this[2];
  v6 = a3;
  v36 = v4;
  if ( (v4[3] - (int)v5) / 12 >= a3 )
  {
    result = (unsigned int)((unsigned __int64)(715827883LL * (v5 - a2)) >> 32) >> 31;
    if ( (v5 - a2) / 12 >= a3 )
    {
      if ( a3 )
      {
        v30 = 12 * a3;
        v31 = &v5[-12 * a3];
        for ( i = v5; v31 != v5; i += 12 )
        {
          if ( i )
          {
            *(_DWORD *)i = *(_DWORD *)v31;
            *((_DWORD *)i + 1) = *((_DWORD *)v31 + 1);
            *((_DWORD *)i + 2) = *((_DWORD *)v31 + 2);
            v30 = 12 * a3;
            v4 = v36;
          }
          v31 += 12;
        }
        v33 = (_DWORD *)v4[2];
        v34 = (char *)&v33[v30 / 0xFFFFFFFC];
        if ( a2 != (char *)&v33[v30 / 0xFFFFFFFC] )
        {
          do
          {
            v34 -= 12;
            v33 -= 3;
            *v33 = *(_DWORD *)v34;
            v33[1] = *((_DWORD *)v34 + 1);
            v33[2] = *((_DWORD *)v34 + 2);
          }
          while ( v34 != a2 );
          v4 = v36;
        }
        result = (unsigned int)a2;
        if ( a2 != &a2[v30] )
        {
          do
          {
            v35 = (_DWORD *)result;
            result += 12;
            *v35 = *a4;
            v35[1] = a4[1];
            v35[2] = a4[2];
          }
          while ( (char *)result != &a2[v30] );
          v4 = v36;
        }
        v4[2] += v30;
      }
    }
    else
    {
      v22 = 12 * a3;
      v39 = 12 * a3;
      v23 = &a2[12 * a3];
      v41 = v23;
      if ( a2 != v5 )
      {
        v24 = &v23[-v22];
        do
        {
          if ( v23 )
          {
            *(_DWORD *)v23 = *(_DWORD *)v24;
            *((_DWORD *)v23 + 1) = *((_DWORD *)v24 + 1);
            v22 = v39;
            *((_DWORD *)v23 + 2) = *((_DWORD *)v24 + 2);
            v23 = v41;
            v4 = v36;
          }
          v24 += 12;
          v23 += 12;
          v41 = v23;
        }
        while ( v24 != v5 );
      }
      v25 = (char *)v4[2];
      for ( j = v6 - (v25 - a2) / 12; j; --j )
      {
        if ( v25 )
        {
          *(_DWORD *)v25 = *a4;
          *((_DWORD *)v25 + 1) = a4[1];
          *((_DWORD *)v25 + 2) = a4[2];
        }
        v25 += 12;
      }
      v27 = a2;
      v28 = (char *)v36[2];
      if ( a2 != v28 )
      {
        do
        {
          v29 = v27;
          v27 += 12;
          *(_DWORD *)v29 = *a4;
          *((_DWORD *)v29 + 1) = a4[1];
          *((_DWORD *)v29 + 2) = a4[2];
        }
        while ( v27 != v28 );
      }
      result = v22 + v36[2];
      v36[2] = result;
    }
  }
  else
  {
    v7 = v4[1];
    if ( !v7 || (v8 = (int)&v5[-v7] / 12, a3 >= v8) )
      v8 = a3;
    if ( v7 )
      v9 = (int)&v5[-v7] / 12;
    else
      v9 = 0;
    v10 = v9 + v8;
    v40 = v9 + v8;
    if ( (int)(v9 + v8) < 0 )
      v10 = 0;
    v37 = sub_6200DBE0(12 * v10);
    v12 = (_DWORD *)v37;
    for ( k = (char *)v4[1]; k != a2; v12 += 3 )
    {
      if ( v12 )
      {
        *v12 = *(_DWORD *)k;
        v12[1] = *((_DWORD *)k + 1);
        v12[2] = *((_DWORD *)k + 2);
      }
      k += 12;
    }
    v14 = v12;
    if ( v6 )
    {
      v38 = v6;
      do
      {
        if ( v14 )
        {
          *v14 = *a4;
          v14[1] = a4[1];
          v14[2] = a4[2];
        }
        v14 += 3;
        --v38;
      }
      while ( v38 );
    }
    v15 = (char *)v4[2];
    v16 = &v12[3 * v6];
    if ( a2 != v15 )
    {
      v17 = a2;
      do
      {
        if ( v16 )
        {
          *v16 = *(_DWORD *)v17;
          v16[1] = *((_DWORD *)v17 + 1);
          v16[2] = *((_DWORD *)v17 + 2);
        }
        v17 += 12;
        v16 += 3;
      }
      while ( v17 != v15 );
    }
    sub_6200DC70((LPVOID)v36[1]);
    result = v36[1];
    v36[3] = v37 + 12 * v40;
    if ( result )
    {
      v19 = v36[2];
      v36[1] = v37;
      v20 = v19 - result;
      result = (unsigned int)((unsigned __int64)(715827883LL * (int)(v19 - result)) >> 32) >> 31;
      v6 += v20 / 12;
    }
    else
    {
      v36[1] = v37;
    }
    v36[2] = v37 + 12 * v6;
  }
  return result;
}

/* ===== nullsub_2 ===== */
/* 62007E10..62007E13  3 B */
void __stdcall nullsub_2(int a1, int a2)
{
  ;
}

/* ===== sub_62007E20 ===== */
/* 62007E20..62007E2E  14 B */
_DWORD *__thiscall sub_62007E20(_DWORD **this, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a2;
  *a2 = *this[1];
  return result;
}

/* ===== sub_62007E30 ===== */
/* 62007E30..6200822D  1021 B */
_DWORD *__thiscall sub_62007E30(_DWORD *this, _DWORD *a2, _DWORD *a3)
{
  _DWORD *v3; // edi
  _DWORD *v4; // esi
  _DWORD *v5; // ebx
  _DWORD *v6; // ebp
  _DWORD *v7; // eax
  _DWORD *i; // ecx
  _DWORD *v9; // edx
  _DWORD *v10; // ebp
  int v11; // eax
  _DWORD *v12; // eax
  int v13; // eax
  _DWORD *v14; // ecx
  int v15; // eax
  _DWORD *v16; // eax
  _DWORD *v17; // eax
  _DWORD *v18; // ecx
  _DWORD *v19; // eax
  int v20; // ebp
  _DWORD *j; // ecx
  _DWORD *v22; // eax
  int v23; // ecx
  _DWORD *v24; // eax
  int v25; // eax
  _DWORD *v26; // ecx
  int v27; // edx
  _DWORD *v28; // edx
  _DWORD *v29; // eax
  int v30; // ecx
  int v31; // edx
  int v32; // edx
  _DWORD *v33; // edx
  int v34; // ecx
  int v35; // edx
  int v36; // edx
  _DWORD *v37; // edx
  _DWORD *v38; // eax
  _DWORD *v39; // ecx
  int v40; // edx
  _DWORD *v41; // edx
  _DWORD *v42; // ecx
  int v43; // edx
  _DWORD *v44; // edx
  int v45; // edx
  int v46; // edx
  _DWORD *v47; // edx
  _DWORD *v48; // ecx
  _DWORD *result; // eax
  _DWORD *v51; // [esp+14h] [ebp-Ch]
  _DWORD *v52; // [esp+18h] [ebp-8h]
  char v53[4]; // [esp+1Ch] [ebp-4h] BYREF

  v3 = a3;
  sub_62009E60(&a3);
  v4 = (_DWORD *)*v3;
  v5 = v3 + 2;
  v51 = v3;
  v6 = v3 + 2;
  if ( *v3 == dword_6203061C )
  {
    v4 = (_DWORD *)*v5;
  }
  else
  {
    v7 = (_DWORD *)*v5;
    if ( *v5 != dword_6203061C )
    {
      for ( i = (_DWORD *)*v7; i != (_DWORD *)dword_6203061C; i = (_DWORD *)*i )
        v7 = i;
      v4 = (_DWORD *)v7[2];
      v6 = v7 + 2;
      v51 = v7;
    }
  }
  std::_Lockit::_Lockit((std::_Lockit *)v53);
  v9 = v51;
  if ( v51 == v3 )
  {
    v14 = this;
    v4[1] = v51[1];
    v15 = this[1];
    if ( *(_DWORD **)(v15 + 4) == v3 )
    {
      *(_DWORD *)(v15 + 4) = v4;
    }
    else
    {
      v16 = (_DWORD *)v3[1];
      if ( (_DWORD *)*v16 == v3 )
        *v16 = v4;
      else
        v16[2] = v4;
    }
    v17 = (_DWORD *)this[1];
    v52 = v17;
    if ( (_DWORD *)*v17 == v3 )
    {
      if ( *v5 == dword_6203061C )
      {
        *v17 = v3[1];
      }
      else
      {
        v18 = v4;
        if ( *v4 != dword_6203061C )
        {
          v19 = (_DWORD *)*v4;
          do
          {
            v18 = v19;
            v19 = (_DWORD *)*v19;
          }
          while ( v19 != (_DWORD *)dword_6203061C );
          v17 = v52;
        }
        *v17 = v18;
        v14 = this;
      }
    }
    v20 = v14[1];
    if ( *(_DWORD **)(v20 + 8) == v3 )
    {
      if ( *v3 == dword_6203061C )
      {
        j = (_DWORD *)v3[1];
      }
      else
      {
        v22 = (_DWORD *)v4[2];
        for ( j = v4; v22 != (_DWORD *)dword_6203061C; v22 = (_DWORD *)v22[2] )
          j = v22;
      }
      *(_DWORD *)(v20 + 8) = j;
    }
    v10 = this;
  }
  else
  {
    *(_DWORD *)(*v3 + 4) = v51;
    *v51 = *v3;
    if ( v51 == (_DWORD *)*v5 )
    {
      v4[1] = v51;
    }
    else
    {
      v4[1] = v51[1];
      *(_DWORD *)v51[1] = v4;
      *v6 = *v5;
      *(_DWORD *)(*v5 + 4) = v51;
    }
    v10 = this;
    v11 = this[1];
    if ( *(_DWORD **)(v11 + 4) == v3 )
    {
      *(_DWORD *)(v11 + 4) = v51;
    }
    else
    {
      v12 = (_DWORD *)v3[1];
      if ( (_DWORD *)*v12 == v3 )
        *v12 = v51;
      else
        v12[2] = v51;
    }
    v51 = v3;
    v9[1] = v3[1];
    v13 = v9[4];
    v9[4] = v3[4];
    v3[4] = v13;
    v9 = v3;
  }
  if ( v9[4] == 1 )
  {
    for ( ; v4 != *(_DWORD **)(v10[1] + 4); v4 = (_DWORD *)v4[1] )
    {
      if ( v4[4] != 1 )
        break;
      v23 = v4[1];
      v24 = *(_DWORD **)v23;
      if ( v4 == *(_DWORD **)v23 )
      {
        v24 = *(_DWORD **)(v23 + 8);
        if ( !v24[4] )
        {
          v24[4] = 1;
          *(_DWORD *)(v4[1] + 16) = 0;
          v25 = v4[1];
          v26 = *(_DWORD **)(v25 + 8);
          *(_DWORD *)(v25 + 8) = *v26;
          if ( *v26 != dword_6203061C )
            *(_DWORD *)(*v26 + 4) = v25;
          v26[1] = *(_DWORD *)(v25 + 4);
          v27 = v10[1];
          if ( v25 == *(_DWORD *)(v27 + 4) )
          {
            *(_DWORD *)(v27 + 4) = v26;
          }
          else
          {
            v28 = *(_DWORD **)(v25 + 4);
            if ( v25 == *v28 )
              *v28 = v26;
            else
              v28[2] = v26;
          }
          *v26 = v25;
          *(_DWORD *)(v25 + 4) = v26;
          v24 = *(_DWORD **)(v4[1] + 8);
        }
        if ( *(_DWORD *)(*v24 + 16) != 1 || *(_DWORD *)(v24[2] + 16) != 1 )
        {
          if ( *(_DWORD *)(v24[2] + 16) == 1 )
          {
            *(_DWORD *)(*v24 + 16) = 1;
            v34 = *v24;
            v24[4] = 0;
            *v24 = *(_DWORD *)(v34 + 8);
            v35 = *(_DWORD *)(v34 + 8);
            if ( v35 != dword_6203061C )
              *(_DWORD *)(v35 + 4) = v24;
            *(_DWORD *)(v34 + 4) = v24[1];
            v36 = v10[1];
            if ( v24 == *(_DWORD **)(v36 + 4) )
            {
              *(_DWORD *)(v36 + 4) = v34;
            }
            else
            {
              v37 = (_DWORD *)v24[1];
              if ( v24 == (_DWORD *)v37[2] )
                v37[2] = v34;
              else
                *v37 = v34;
            }
            *(_DWORD *)(v34 + 8) = v24;
            v24[1] = v34;
            v24 = *(_DWORD **)(v4[1] + 8);
          }
          v24[4] = *(_DWORD *)(v4[1] + 16);
          *(_DWORD *)(v4[1] + 16) = 1;
          *(_DWORD *)(v24[2] + 16) = 1;
          v38 = (_DWORD *)v4[1];
          v39 = (_DWORD *)v38[2];
          v38[2] = *v39;
          if ( *v39 != dword_6203061C )
            *(_DWORD *)(*v39 + 4) = v38;
          v39[1] = v38[1];
          v40 = v10[1];
          if ( v38 == *(_DWORD **)(v40 + 4) )
          {
            *(_DWORD *)(v40 + 4) = v39;
            *v39 = v38;
          }
          else
          {
            v41 = (_DWORD *)v38[1];
            if ( v38 == (_DWORD *)*v41 )
              *v41 = v39;
            else
              v41[2] = v39;
            *v39 = v38;
          }
LABEL_100:
          v38[1] = v39;
          break;
        }
      }
      else
      {
        if ( !v24[4] )
        {
          v24[4] = 1;
          *(_DWORD *)(v4[1] + 16) = 0;
          v29 = (_DWORD *)v4[1];
          v30 = *v29;
          *v29 = *(_DWORD *)(*v29 + 8);
          v31 = *(_DWORD *)(v30 + 8);
          if ( v31 != dword_6203061C )
            *(_DWORD *)(v31 + 4) = v29;
          *(_DWORD *)(v30 + 4) = v29[1];
          v32 = v10[1];
          if ( v29 == *(_DWORD **)(v32 + 4) )
          {
            *(_DWORD *)(v32 + 4) = v30;
          }
          else
          {
            v33 = (_DWORD *)v29[1];
            if ( v29 == (_DWORD *)v33[2] )
              v33[2] = v30;
            else
              *v33 = v30;
          }
          *(_DWORD *)(v30 + 8) = v29;
          v29[1] = v30;
          v24 = *(_DWORD **)v4[1];
        }
        if ( *(_DWORD *)(v24[2] + 16) != 1 || *(_DWORD *)(*v24 + 16) != 1 )
        {
          if ( *(_DWORD *)(*v24 + 16) == 1 )
          {
            *(_DWORD *)(v24[2] + 16) = 1;
            v42 = (_DWORD *)v24[2];
            v24[4] = 0;
            v24[2] = *v42;
            if ( *v42 != dword_6203061C )
              *(_DWORD *)(*v42 + 4) = v24;
            v42[1] = v24[1];
            v43 = v10[1];
            if ( v24 == *(_DWORD **)(v43 + 4) )
            {
              *(_DWORD *)(v43 + 4) = v42;
            }
            else
            {
              v44 = (_DWORD *)v24[1];
              if ( v24 == (_DWORD *)*v44 )
                *v44 = v42;
              else
                v44[2] = v42;
            }
            *v42 = v24;
            v24[1] = v42;
            v24 = *(_DWORD **)v4[1];
          }
          v24[4] = *(_DWORD *)(v4[1] + 16);
          *(_DWORD *)(v4[1] + 16) = 1;
          *(_DWORD *)(*v24 + 16) = 1;
          v38 = (_DWORD *)v4[1];
          v39 = (_DWORD *)*v38;
          *v38 = *(_DWORD *)(*v38 + 8);
          v45 = v39[2];
          if ( v45 != dword_6203061C )
            *(_DWORD *)(v45 + 4) = v38;
          v39[1] = v38[1];
          v46 = v10[1];
          if ( v38 == *(_DWORD **)(v46 + 4) )
          {
            *(_DWORD *)(v46 + 4) = v39;
          }
          else
          {
            v47 = (_DWORD *)v38[1];
            if ( v38 == (_DWORD *)v47[2] )
              v47[2] = v39;
            else
              *v47 = v39;
          }
          v39[2] = v38;
          goto LABEL_100;
        }
      }
      v24[4] = 0;
    }
    v4[4] = 1;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)v53);
  sub_6200DC70(v51);
  v48 = a3;
  --v10[3];
  result = a2;
  *a2 = v48;
  return result;
}

/* ===== sub_62008230 ===== */
/* 62008230..62008258  40 B */
_BYTE *__thiscall sub_62008230(_BYTE *this, char *a2, char a3, _BYTE *a4)
{
  char v5; // al

  *this = *a4;
  v5 = *a2;
  this[8] = a3;
  this[1] = v5;
  sub_620094A0(this);
  return this;
}

/* ===== sub_62008260 ===== */
/* 62008260..620084A1  577 B */
int __thiscall sub_62008260(int this, int a2, _DWORD *a3)
{
  _DWORD *v4; // ebx
  bool v5; // al
  _DWORD *v6; // ecx
  _DWORD *v7; // esi
  _DWORD *v8; // ebp
  _DWORD *v9; // eax
  _DWORD *v10; // eax
  _DWORD *v11; // ebp
  int v12; // eax
  _DWORD *v13; // ecx
  _DWORD *v14; // eax
  _DWORD *v15; // esi
  _DWORD *v16; // eax
  _DWORD *v17; // edx
  _DWORD *v18; // ecx
  int v19; // ecx
  int result; // eax
  _DWORD *v21; // edx
  int v22; // edx
  int v23; // edx
  _DWORD *v24; // [esp+10h] [ebp-4h] BYREF

  v4 = a3;
  v5 = 1;
  v6 = *(_DWORD **)(this + 4);
  v7 = v6;
  v8 = (_DWORD *)v6[1];
  while ( v8 != (_DWORD *)dword_62030630 )
  {
    v7 = v8;
    v5 = a3[1] < v8[4];
    if ( a3[1] >= v8[4] )
      v8 = (_DWORD *)v8[2];
    else
      v8 = (_DWORD *)*v8;
  }
  if ( *(_BYTE *)(this + 8) )
  {
    v9 = (_DWORD *)sub_62009D20(v7, 0);
    a3 = v9;
    *v9 = dword_62030630;
    v9[2] = dword_62030630;
    sub_6200A0E0(v9 + 3, v4);
    v10 = *(_DWORD **)(this + 4);
    ++*(_DWORD *)(this + 12);
    if ( v7 == v10 || v8 != (_DWORD *)dword_62030630 || v4[1] < v7[4] )
    {
      v13 = a3;
      *v7 = a3;
      v14 = *(_DWORD **)(this + 4);
      if ( v7 == v14 )
      {
        v14[1] = v13;
        *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = v13;
      }
      else if ( v7 == (_DWORD *)*v14 )
      {
        *v14 = a3;
      }
      v11 = a3;
    }
    else
    {
      v11 = a3;
      v7[2] = a3;
      v12 = *(_DWORD *)(this + 4);
      if ( v7 == *(_DWORD **)(v12 + 8) )
        *(_DWORD *)(v12 + 8) = v11;
    }
    v15 = v11;
    while ( v15 != *(_DWORD **)(*(_DWORD *)(this + 4) + 4) )
    {
      v16 = (_DWORD *)v15[1];
      if ( v16[6] )
        break;
      v17 = (_DWORD *)v16[1];
      v18 = (_DWORD *)*v17;
      if ( v16 == (_DWORD *)*v17 )
      {
        v19 = v17[2];
        if ( *(_DWORD *)(v19 + 24) )
        {
          if ( v15 == (_DWORD *)v16[2] )
          {
            v15 = (_DWORD *)v15[1];
            sub_620097B0(v16);
          }
          *(_DWORD *)(v15[1] + 24) = 1;
          *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 24) = 0;
          sub_62009810(*(_DWORD *)(v15[1] + 4));
        }
        else
        {
          v16[6] = 1;
          *(_DWORD *)(v19 + 24) = 1;
          *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 24) = 0;
          v15 = *(_DWORD **)(v15[1] + 4);
        }
      }
      else if ( v18[6] )
      {
        if ( v15 == (_DWORD *)*v16 )
        {
          v15 = (_DWORD *)v15[1];
          sub_62009810(v16);
        }
        *(_DWORD *)(v15[1] + 24) = 1;
        *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 24) = 0;
        sub_620097B0(*(_DWORD *)(v15[1] + 4));
      }
      else
      {
        v16[6] = 1;
        v18[6] = 1;
        *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 24) = 0;
        v15 = *(_DWORD **)(v15[1] + 4);
      }
    }
    *(_DWORD *)(*(_DWORD *)(*(_DWORD *)(this + 4) + 4) + 24) = 1;
    result = a2;
    *(_DWORD *)a2 = v11;
    *(_BYTE *)(a2 + 4) = 1;
  }
  else
  {
    v21 = v7;
    v24 = v7;
    if ( v5 )
    {
      if ( v7 == (_DWORD *)*v6 )
      {
        v22 = *(_DWORD *)sub_62009540(&a3, v8, v7, a3);
        result = a2;
        *(_DWORD *)a2 = v22;
        *(_BYTE *)(a2 + 4) = 1;
        return result;
      }
      sub_62009D40(&v24);
      v21 = v24;
    }
    if ( v21[4] >= v4[1] )
    {
      result = a2;
      *(_DWORD *)a2 = v21;
      *(_BYTE *)(a2 + 4) = 0;
    }
    else
    {
      v23 = *(_DWORD *)sub_62009540(&a3, v8, v7, v4);
      result = a2;
      *(_DWORD *)a2 = v23;
      *(_BYTE *)(a2 + 4) = 1;
    }
  }
  return result;
}

/* ===== sub_620084B0 ===== */
/* 620084B0..620088AD  1021 B */
_DWORD *__thiscall sub_620084B0(_DWORD *this, _DWORD *a2, _DWORD *a3)
{
  _DWORD *v3; // edi
  _DWORD *v4; // esi
  _DWORD *v5; // ebx
  _DWORD *v6; // ebp
  _DWORD *v7; // eax
  _DWORD *i; // ecx
  _DWORD *v9; // edx
  _DWORD *v10; // ebp
  int v11; // eax
  _DWORD *v12; // eax
  int v13; // eax
  _DWORD *v14; // ecx
  int v15; // eax
  _DWORD *v16; // eax
  _DWORD *v17; // eax
  _DWORD *v18; // ecx
  _DWORD *v19; // eax
  int v20; // ebp
  _DWORD *j; // ecx
  _DWORD *v22; // eax
  int v23; // ecx
  _DWORD *v24; // eax
  int v25; // eax
  _DWORD *v26; // ecx
  int v27; // edx
  _DWORD *v28; // edx
  _DWORD *v29; // eax
  int v30; // ecx
  int v31; // edx
  int v32; // edx
  _DWORD *v33; // edx
  int v34; // ecx
  int v35; // edx
  int v36; // edx
  _DWORD *v37; // edx
  _DWORD *v38; // eax
  _DWORD *v39; // ecx
  int v40; // edx
  _DWORD *v41; // edx
  _DWORD *v42; // ecx
  int v43; // edx
  _DWORD *v44; // edx
  int v45; // edx
  int v46; // edx
  _DWORD *v47; // edx
  _DWORD *v48; // ecx
  _DWORD *result; // eax
  _DWORD *v51; // [esp+14h] [ebp-Ch]
  _DWORD *v52; // [esp+18h] [ebp-8h]
  char v53[4]; // [esp+1Ch] [ebp-4h] BYREF

  v3 = a3;
  sub_62009EB0(&a3);
  v4 = (_DWORD *)*v3;
  v5 = v3 + 2;
  v51 = v3;
  v6 = v3 + 2;
  if ( *v3 == dword_62030630 )
  {
    v4 = (_DWORD *)*v5;
  }
  else
  {
    v7 = (_DWORD *)*v5;
    if ( *v5 != dword_62030630 )
    {
      for ( i = (_DWORD *)*v7; i != (_DWORD *)dword_62030630; i = (_DWORD *)*i )
        v7 = i;
      v4 = (_DWORD *)v7[2];
      v6 = v7 + 2;
      v51 = v7;
    }
  }
  std::_Lockit::_Lockit((std::_Lockit *)v53);
  v9 = v51;
  if ( v51 == v3 )
  {
    v14 = this;
    v4[1] = v51[1];
    v15 = this[1];
    if ( *(_DWORD **)(v15 + 4) == v3 )
    {
      *(_DWORD *)(v15 + 4) = v4;
    }
    else
    {
      v16 = (_DWORD *)v3[1];
      if ( (_DWORD *)*v16 == v3 )
        *v16 = v4;
      else
        v16[2] = v4;
    }
    v17 = (_DWORD *)this[1];
    v52 = v17;
    if ( (_DWORD *)*v17 == v3 )
    {
      if ( *v5 == dword_62030630 )
      {
        *v17 = v3[1];
      }
      else
      {
        v18 = v4;
        if ( *v4 != dword_62030630 )
        {
          v19 = (_DWORD *)*v4;
          do
          {
            v18 = v19;
            v19 = (_DWORD *)*v19;
          }
          while ( v19 != (_DWORD *)dword_62030630 );
          v17 = v52;
        }
        *v17 = v18;
        v14 = this;
      }
    }
    v20 = v14[1];
    if ( *(_DWORD **)(v20 + 8) == v3 )
    {
      if ( *v3 == dword_62030630 )
      {
        j = (_DWORD *)v3[1];
      }
      else
      {
        v22 = (_DWORD *)v4[2];
        for ( j = v4; v22 != (_DWORD *)dword_62030630; v22 = (_DWORD *)v22[2] )
          j = v22;
      }
      *(_DWORD *)(v20 + 8) = j;
    }
    v10 = this;
  }
  else
  {
    *(_DWORD *)(*v3 + 4) = v51;
    *v51 = *v3;
    if ( v51 == (_DWORD *)*v5 )
    {
      v4[1] = v51;
    }
    else
    {
      v4[1] = v51[1];
      *(_DWORD *)v51[1] = v4;
      *v6 = *v5;
      *(_DWORD *)(*v5 + 4) = v51;
    }
    v10 = this;
    v11 = this[1];
    if ( *(_DWORD **)(v11 + 4) == v3 )
    {
      *(_DWORD *)(v11 + 4) = v51;
    }
    else
    {
      v12 = (_DWORD *)v3[1];
      if ( (_DWORD *)*v12 == v3 )
        *v12 = v51;
      else
        v12[2] = v51;
    }
    v51 = v3;
    v9[1] = v3[1];
    v13 = v9[6];
    v9[6] = v3[6];
    v3[6] = v13;
    v9 = v3;
  }
  if ( v9[6] == 1 )
  {
    for ( ; v4 != *(_DWORD **)(v10[1] + 4); v4 = (_DWORD *)v4[1] )
    {
      if ( v4[6] != 1 )
        break;
      v23 = v4[1];
      v24 = *(_DWORD **)v23;
      if ( v4 == *(_DWORD **)v23 )
      {
        v24 = *(_DWORD **)(v23 + 8);
        if ( !v24[6] )
        {
          v24[6] = 1;
          *(_DWORD *)(v4[1] + 24) = 0;
          v25 = v4[1];
          v26 = *(_DWORD **)(v25 + 8);
          *(_DWORD *)(v25 + 8) = *v26;
          if ( *v26 != dword_62030630 )
            *(_DWORD *)(*v26 + 4) = v25;
          v26[1] = *(_DWORD *)(v25 + 4);
          v27 = v10[1];
          if ( v25 == *(_DWORD *)(v27 + 4) )
          {
            *(_DWORD *)(v27 + 4) = v26;
          }
          else
          {
            v28 = *(_DWORD **)(v25 + 4);
            if ( v25 == *v28 )
              *v28 = v26;
            else
              v28[2] = v26;
          }
          *v26 = v25;
          *(_DWORD *)(v25 + 4) = v26;
          v24 = *(_DWORD **)(v4[1] + 8);
        }
        if ( *(_DWORD *)(*v24 + 24) != 1 || *(_DWORD *)(v24[2] + 24) != 1 )
        {
          if ( *(_DWORD *)(v24[2] + 24) == 1 )
          {
            *(_DWORD *)(*v24 + 24) = 1;
            v34 = *v24;
            v24[6] = 0;
            *v24 = *(_DWORD *)(v34 + 8);
            v35 = *(_DWORD *)(v34 + 8);
            if ( v35 != dword_62030630 )
              *(_DWORD *)(v35 + 4) = v24;
            *(_DWORD *)(v34 + 4) = v24[1];
            v36 = v10[1];
            if ( v24 == *(_DWORD **)(v36 + 4) )
            {
              *(_DWORD *)(v36 + 4) = v34;
            }
            else
            {
              v37 = (_DWORD *)v24[1];
              if ( v24 == (_DWORD *)v37[2] )
                v37[2] = v34;
              else
                *v37 = v34;
            }
            *(_DWORD *)(v34 + 8) = v24;
            v24[1] = v34;
            v24 = *(_DWORD **)(v4[1] + 8);
          }
          v24[6] = *(_DWORD *)(v4[1] + 24);
          *(_DWORD *)(v4[1] + 24) = 1;
          *(_DWORD *)(v24[2] + 24) = 1;
          v38 = (_DWORD *)v4[1];
          v39 = (_DWORD *)v38[2];
          v38[2] = *v39;
          if ( *v39 != dword_62030630 )
            *(_DWORD *)(*v39 + 4) = v38;
          v39[1] = v38[1];
          v40 = v10[1];
          if ( v38 == *(_DWORD **)(v40 + 4) )
          {
            *(_DWORD *)(v40 + 4) = v39;
            *v39 = v38;
          }
          else
          {
            v41 = (_DWORD *)v38[1];
            if ( v38 == (_DWORD *)*v41 )
              *v41 = v39;
            else
              v41[2] = v39;
            *v39 = v38;
          }
LABEL_100:
          v38[1] = v39;
          break;
        }
      }
      else
      {
        if ( !v24[6] )
        {
          v24[6] = 1;
          *(_DWORD *)(v4[1] + 24) = 0;
          v29 = (_DWORD *)v4[1];
          v30 = *v29;
          *v29 = *(_DWORD *)(*v29 + 8);
          v31 = *(_DWORD *)(v30 + 8);
          if ( v31 != dword_62030630 )
            *(_DWORD *)(v31 + 4) = v29;
          *(_DWORD *)(v30 + 4) = v29[1];
          v32 = v10[1];
          if ( v29 == *(_DWORD **)(v32 + 4) )
          {
            *(_DWORD *)(v32 + 4) = v30;
          }
          else
          {
            v33 = (_DWORD *)v29[1];
            if ( v29 == (_DWORD *)v33[2] )
              v33[2] = v30;
            else
              *v33 = v30;
          }
          *(_DWORD *)(v30 + 8) = v29;
          v29[1] = v30;
          v24 = *(_DWORD **)v4[1];
        }
        if ( *(_DWORD *)(v24[2] + 24) != 1 || *(_DWORD *)(*v24 + 24) != 1 )
        {
          if ( *(_DWORD *)(*v24 + 24) == 1 )
          {
            *(_DWORD *)(v24[2] + 24) = 1;
            v42 = (_DWORD *)v24[2];
            v24[6] = 0;
            v24[2] = *v42;
            if ( *v42 != dword_62030630 )
              *(_DWORD *)(*v42 + 4) = v24;
            v42[1] = v24[1];
            v43 = v10[1];
            if ( v24 == *(_DWORD **)(v43 + 4) )
            {
              *(_DWORD *)(v43 + 4) = v42;
            }
            else
            {
              v44 = (_DWORD *)v24[1];
              if ( v24 == (_DWORD *)*v44 )
                *v44 = v42;
              else
                v44[2] = v42;
            }
            *v42 = v24;
            v24[1] = v42;
            v24 = *(_DWORD **)v4[1];
          }
          v24[6] = *(_DWORD *)(v4[1] + 24);
          *(_DWORD *)(v4[1] + 24) = 1;
          *(_DWORD *)(*v24 + 24) = 1;
          v38 = (_DWORD *)v4[1];
          v39 = (_DWORD *)*v38;
          *v38 = *(_DWORD *)(*v38 + 8);
          v45 = v39[2];
          if ( v45 != dword_62030630 )
            *(_DWORD *)(v45 + 4) = v38;
          v39[1] = v38[1];
          v46 = v10[1];
          if ( v38 == *(_DWORD **)(v46 + 4) )
          {
            *(_DWORD *)(v46 + 4) = v39;
          }
          else
          {
            v47 = (_DWORD *)v38[1];
            if ( v38 == (_DWORD *)v47[2] )
              v47[2] = v39;
            else
              *v47 = v39;
          }
          v39[2] = v38;
          goto LABEL_100;
        }
      }
      v24[6] = 0;
    }
    v4[6] = 1;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)v53);
  sub_6200DC70(v51);
  v48 = a3;
  --v10[3];
  result = a2;
  *a2 = v48;
  return result;
}

/* ===== sub_620088B0 ===== */
/* 620088B0..620088BE  14 B */
_DWORD *__thiscall sub_620088B0(_DWORD **this, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a2;
  *a2 = *this[1];
  return result;
}

/* ===== sub_620088C0 ===== */
/* 620088C0..62008AFE  574 B */
int __thiscall sub_620088C0(int this, int a2, _DWORD *a3)
{
  _DWORD *v4; // ebx
  bool v5; // al
  _DWORD *v6; // ecx
  _DWORD *v7; // esi
  _DWORD *v8; // ebp
  _DWORD *v9; // eax
  _DWORD *v10; // eax
  _DWORD *v11; // ebp
  int v12; // eax
  _DWORD *v13; // ecx
  _DWORD *v14; // eax
  _DWORD *v15; // esi
  _DWORD *v16; // eax
  _DWORD *v17; // edx
  _DWORD *v18; // ecx
  int v19; // ecx
  int result; // eax
  _DWORD *v21; // edx
  int v22; // edx
  int v23; // edx
  _DWORD *v24; // [esp+10h] [ebp-4h] BYREF

  v4 = a3;
  v5 = 1;
  v6 = *(_DWORD **)(this + 4);
  v7 = v6;
  v8 = (_DWORD *)v6[1];
  while ( v8 != (_DWORD *)dword_62030620 )
  {
    v7 = v8;
    v5 = *a3 < v8[3];
    if ( *a3 >= v8[3] )
      v8 = (_DWORD *)v8[2];
    else
      v8 = (_DWORD *)*v8;
  }
  if ( *(_BYTE *)(this + 8) )
  {
    v9 = (_DWORD *)sub_62009DE0(v7, 0);
    a3 = v9;
    *v9 = dword_62030620;
    v9[2] = dword_62030620;
    sub_6200A100(v9 + 3, v4);
    v10 = *(_DWORD **)(this + 4);
    ++*(_DWORD *)(this + 12);
    if ( v7 == v10 || v8 != (_DWORD *)dword_62030620 || *v4 < v7[3] )
    {
      v13 = a3;
      *v7 = a3;
      v14 = *(_DWORD **)(this + 4);
      if ( v7 == v14 )
      {
        v14[1] = v13;
        *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = v13;
      }
      else if ( v7 == (_DWORD *)*v14 )
      {
        *v14 = a3;
      }
      v11 = a3;
    }
    else
    {
      v11 = a3;
      v7[2] = a3;
      v12 = *(_DWORD *)(this + 4);
      if ( v7 == *(_DWORD **)(v12 + 8) )
        *(_DWORD *)(v12 + 8) = v11;
    }
    v15 = v11;
    while ( v15 != *(_DWORD **)(*(_DWORD *)(this + 4) + 4) )
    {
      v16 = (_DWORD *)v15[1];
      if ( v16[5] )
        break;
      v17 = (_DWORD *)v16[1];
      v18 = (_DWORD *)*v17;
      if ( v16 == (_DWORD *)*v17 )
      {
        v19 = v17[2];
        if ( *(_DWORD *)(v19 + 20) )
        {
          if ( v15 == (_DWORD *)v16[2] )
          {
            v15 = (_DWORD *)v15[1];
            sub_62009BB0(v16);
          }
          *(_DWORD *)(v15[1] + 20) = 1;
          *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 20) = 0;
          sub_62009C30(*(_DWORD *)(v15[1] + 4));
        }
        else
        {
          v16[5] = 1;
          *(_DWORD *)(v19 + 20) = 1;
          *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 20) = 0;
          v15 = *(_DWORD **)(v15[1] + 4);
        }
      }
      else if ( v18[5] )
      {
        if ( v15 == (_DWORD *)*v16 )
        {
          v15 = (_DWORD *)v15[1];
          sub_62009C30(v16);
        }
        *(_DWORD *)(v15[1] + 20) = 1;
        *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 20) = 0;
        sub_62009BB0(*(_DWORD *)(v15[1] + 4));
      }
      else
      {
        v16[5] = 1;
        v18[5] = 1;
        *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 20) = 0;
        v15 = *(_DWORD **)(v15[1] + 4);
      }
    }
    *(_DWORD *)(*(_DWORD *)(*(_DWORD *)(this + 4) + 4) + 20) = 1;
    result = a2;
    *(_DWORD *)a2 = v11;
    *(_BYTE *)(a2 + 4) = 1;
  }
  else
  {
    v21 = v7;
    v24 = v7;
    if ( v5 )
    {
      if ( v7 == (_DWORD *)*v6 )
      {
        v22 = *(_DWORD *)sub_62009940(&a3, v8, v7, a3);
        result = a2;
        *(_DWORD *)a2 = v22;
        *(_BYTE *)(a2 + 4) = 1;
        return result;
      }
      sub_62009E00(&v24);
      v21 = v24;
    }
    if ( v21[3] >= *v4 )
    {
      result = a2;
      *(_DWORD *)a2 = v21;
      *(_BYTE *)(a2 + 4) = 0;
    }
    else
    {
      v23 = *(_DWORD *)sub_62009940(&a3, v8, v7, v4);
      result = a2;
      *(_DWORD *)a2 = v23;
      *(_BYTE *)(a2 + 4) = 1;
    }
  }
  return result;
}

/* ===== sub_62008B00 ===== */
/* 62008B00..62008EFD  1021 B */
_DWORD *__thiscall sub_62008B00(_DWORD *this, _DWORD *a2, _DWORD *a3)
{
  _DWORD *v3; // edi
  _DWORD *v4; // esi
  _DWORD *v5; // ebx
  _DWORD *v6; // ebp
  _DWORD *v7; // eax
  _DWORD *i; // ecx
  _DWORD *v9; // edx
  _DWORD *v10; // ebp
  int v11; // eax
  _DWORD *v12; // eax
  int v13; // eax
  _DWORD *v14; // ecx
  int v15; // eax
  _DWORD *v16; // eax
  _DWORD *v17; // eax
  _DWORD *v18; // ecx
  _DWORD *v19; // eax
  int v20; // ebp
  _DWORD *j; // ecx
  _DWORD *v22; // eax
  int v23; // ecx
  _DWORD *v24; // eax
  int v25; // eax
  _DWORD *v26; // ecx
  int v27; // edx
  _DWORD *v28; // edx
  _DWORD *v29; // eax
  int v30; // ecx
  int v31; // edx
  int v32; // edx
  _DWORD *v33; // edx
  int v34; // ecx
  int v35; // edx
  int v36; // edx
  _DWORD *v37; // edx
  _DWORD *v38; // eax
  _DWORD *v39; // ecx
  int v40; // edx
  _DWORD *v41; // edx
  _DWORD *v42; // ecx
  int v43; // edx
  _DWORD *v44; // edx
  int v45; // edx
  int v46; // edx
  _DWORD *v47; // edx
  _DWORD *v48; // ecx
  _DWORD *result; // eax
  _DWORD *v51; // [esp+14h] [ebp-Ch]
  _DWORD *v52; // [esp+18h] [ebp-8h]
  char v53[4]; // [esp+1Ch] [ebp-4h] BYREF

  v3 = a3;
  sub_62008F70(&a3);
  v4 = (_DWORD *)*v3;
  v5 = v3 + 2;
  v51 = v3;
  v6 = v3 + 2;
  if ( *v3 == dword_62030620 )
  {
    v4 = (_DWORD *)*v5;
  }
  else
  {
    v7 = (_DWORD *)*v5;
    if ( *v5 != dword_62030620 )
    {
      for ( i = (_DWORD *)*v7; i != (_DWORD *)dword_62030620; i = (_DWORD *)*i )
        v7 = i;
      v4 = (_DWORD *)v7[2];
      v6 = v7 + 2;
      v51 = v7;
    }
  }
  std::_Lockit::_Lockit((std::_Lockit *)v53);
  v9 = v51;
  if ( v51 == v3 )
  {
    v14 = this;
    v4[1] = v51[1];
    v15 = this[1];
    if ( *(_DWORD **)(v15 + 4) == v3 )
    {
      *(_DWORD *)(v15 + 4) = v4;
    }
    else
    {
      v16 = (_DWORD *)v3[1];
      if ( (_DWORD *)*v16 == v3 )
        *v16 = v4;
      else
        v16[2] = v4;
    }
    v17 = (_DWORD *)this[1];
    v52 = v17;
    if ( (_DWORD *)*v17 == v3 )
    {
      if ( *v5 == dword_62030620 )
      {
        *v17 = v3[1];
      }
      else
      {
        v18 = v4;
        if ( *v4 != dword_62030620 )
        {
          v19 = (_DWORD *)*v4;
          do
          {
            v18 = v19;
            v19 = (_DWORD *)*v19;
          }
          while ( v19 != (_DWORD *)dword_62030620 );
          v17 = v52;
        }
        *v17 = v18;
        v14 = this;
      }
    }
    v20 = v14[1];
    if ( *(_DWORD **)(v20 + 8) == v3 )
    {
      if ( *v3 == dword_62030620 )
      {
        j = (_DWORD *)v3[1];
      }
      else
      {
        v22 = (_DWORD *)v4[2];
        for ( j = v4; v22 != (_DWORD *)dword_62030620; v22 = (_DWORD *)v22[2] )
          j = v22;
      }
      *(_DWORD *)(v20 + 8) = j;
    }
    v10 = this;
  }
  else
  {
    *(_DWORD *)(*v3 + 4) = v51;
    *v51 = *v3;
    if ( v51 == (_DWORD *)*v5 )
    {
      v4[1] = v51;
    }
    else
    {
      v4[1] = v51[1];
      *(_DWORD *)v51[1] = v4;
      *v6 = *v5;
      *(_DWORD *)(*v5 + 4) = v51;
    }
    v10 = this;
    v11 = this[1];
    if ( *(_DWORD **)(v11 + 4) == v3 )
    {
      *(_DWORD *)(v11 + 4) = v51;
    }
    else
    {
      v12 = (_DWORD *)v3[1];
      if ( (_DWORD *)*v12 == v3 )
        *v12 = v51;
      else
        v12[2] = v51;
    }
    v51 = v3;
    v9[1] = v3[1];
    v13 = v9[5];
    v9[5] = v3[5];
    v3[5] = v13;
    v9 = v3;
  }
  if ( v9[5] == 1 )
  {
    for ( ; v4 != *(_DWORD **)(v10[1] + 4); v4 = (_DWORD *)v4[1] )
    {
      if ( v4[5] != 1 )
        break;
      v23 = v4[1];
      v24 = *(_DWORD **)v23;
      if ( v4 == *(_DWORD **)v23 )
      {
        v24 = *(_DWORD **)(v23 + 8);
        if ( !v24[5] )
        {
          v24[5] = 1;
          *(_DWORD *)(v4[1] + 20) = 0;
          v25 = v4[1];
          v26 = *(_DWORD **)(v25 + 8);
          *(_DWORD *)(v25 + 8) = *v26;
          if ( *v26 != dword_62030620 )
            *(_DWORD *)(*v26 + 4) = v25;
          v26[1] = *(_DWORD *)(v25 + 4);
          v27 = v10[1];
          if ( v25 == *(_DWORD *)(v27 + 4) )
          {
            *(_DWORD *)(v27 + 4) = v26;
          }
          else
          {
            v28 = *(_DWORD **)(v25 + 4);
            if ( v25 == *v28 )
              *v28 = v26;
            else
              v28[2] = v26;
          }
          *v26 = v25;
          *(_DWORD *)(v25 + 4) = v26;
          v24 = *(_DWORD **)(v4[1] + 8);
        }
        if ( *(_DWORD *)(*v24 + 20) != 1 || *(_DWORD *)(v24[2] + 20) != 1 )
        {
          if ( *(_DWORD *)(v24[2] + 20) == 1 )
          {
            *(_DWORD *)(*v24 + 20) = 1;
            v34 = *v24;
            v24[5] = 0;
            *v24 = *(_DWORD *)(v34 + 8);
            v35 = *(_DWORD *)(v34 + 8);
            if ( v35 != dword_62030620 )
              *(_DWORD *)(v35 + 4) = v24;
            *(_DWORD *)(v34 + 4) = v24[1];
            v36 = v10[1];
            if ( v24 == *(_DWORD **)(v36 + 4) )
            {
              *(_DWORD *)(v36 + 4) = v34;
            }
            else
            {
              v37 = (_DWORD *)v24[1];
              if ( v24 == (_DWORD *)v37[2] )
                v37[2] = v34;
              else
                *v37 = v34;
            }
            *(_DWORD *)(v34 + 8) = v24;
            v24[1] = v34;
            v24 = *(_DWORD **)(v4[1] + 8);
          }
          v24[5] = *(_DWORD *)(v4[1] + 20);
          *(_DWORD *)(v4[1] + 20) = 1;
          *(_DWORD *)(v24[2] + 20) = 1;
          v38 = (_DWORD *)v4[1];
          v39 = (_DWORD *)v38[2];
          v38[2] = *v39;
          if ( *v39 != dword_62030620 )
            *(_DWORD *)(*v39 + 4) = v38;
          v39[1] = v38[1];
          v40 = v10[1];
          if ( v38 == *(_DWORD **)(v40 + 4) )
          {
            *(_DWORD *)(v40 + 4) = v39;
            *v39 = v38;
          }
          else
          {
            v41 = (_DWORD *)v38[1];
            if ( v38 == (_DWORD *)*v41 )
              *v41 = v39;
            else
              v41[2] = v39;
            *v39 = v38;
          }
LABEL_100:
          v38[1] = v39;
          break;
        }
      }
      else
      {
        if ( !v24[5] )
        {
          v24[5] = 1;
          *(_DWORD *)(v4[1] + 20) = 0;
          v29 = (_DWORD *)v4[1];
          v30 = *v29;
          *v29 = *(_DWORD *)(*v29 + 8);
          v31 = *(_DWORD *)(v30 + 8);
          if ( v31 != dword_62030620 )
            *(_DWORD *)(v31 + 4) = v29;
          *(_DWORD *)(v30 + 4) = v29[1];
          v32 = v10[1];
          if ( v29 == *(_DWORD **)(v32 + 4) )
          {
            *(_DWORD *)(v32 + 4) = v30;
          }
          else
          {
            v33 = (_DWORD *)v29[1];
            if ( v29 == (_DWORD *)v33[2] )
              v33[2] = v30;
            else
              *v33 = v30;
          }
          *(_DWORD *)(v30 + 8) = v29;
          v29[1] = v30;
          v24 = *(_DWORD **)v4[1];
        }
        if ( *(_DWORD *)(v24[2] + 20) != 1 || *(_DWORD *)(*v24 + 20) != 1 )
        {
          if ( *(_DWORD *)(*v24 + 20) == 1 )
          {
            *(_DWORD *)(v24[2] + 20) = 1;
            v42 = (_DWORD *)v24[2];
            v24[5] = 0;
            v24[2] = *v42;
            if ( *v42 != dword_62030620 )
              *(_DWORD *)(*v42 + 4) = v24;
            v42[1] = v24[1];
            v43 = v10[1];
            if ( v24 == *(_DWORD **)(v43 + 4) )
            {
              *(_DWORD *)(v43 + 4) = v42;
            }
            else
            {
              v44 = (_DWORD *)v24[1];
              if ( v24 == (_DWORD *)*v44 )
                *v44 = v42;
              else
                v44[2] = v42;
            }
            *v42 = v24;
            v24[1] = v42;
            v24 = *(_DWORD **)v4[1];
          }
          v24[5] = *(_DWORD *)(v4[1] + 20);
          *(_DWORD *)(v4[1] + 20) = 1;
          *(_DWORD *)(*v24 + 20) = 1;
          v38 = (_DWORD *)v4[1];
          v39 = (_DWORD *)*v38;
          *v38 = *(_DWORD *)(*v38 + 8);
          v45 = v39[2];
          if ( v45 != dword_62030620 )
            *(_DWORD *)(v45 + 4) = v38;
          v39[1] = v38[1];
          v46 = v10[1];
          if ( v38 == *(_DWORD **)(v46 + 4) )
          {
            *(_DWORD *)(v46 + 4) = v39;
          }
          else
          {
            v47 = (_DWORD *)v38[1];
            if ( v38 == (_DWORD *)v47[2] )
              v47[2] = v39;
            else
              *v47 = v39;
          }
          v39[2] = v38;
          goto LABEL_100;
        }
      }
      v24[5] = 0;
    }
    v4[5] = 1;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)v53);
  sub_6200DC70(v51);
  v48 = a3;
  --v10[3];
  result = a2;
  *a2 = v48;
  return result;
}

/* ===== sub_62008F00 ===== */
/* 62008F00..62008F68  104 B */
_DWORD *__thiscall sub_62008F00(_DWORD *this, _DWORD *a2, _DWORD *a3)
{
  _DWORD *v3; // ecx
  _DWORD *v4; // eax
  _DWORD *v5; // edx
  _DWORD *result; // eax

  v3 = (_DWORD *)this[1];
  v4 = (_DWORD *)v3[1];
  v5 = v3;
  while ( v4 != (_DWORD *)dword_62030620 )
  {
    if ( v4[3] >= *a3 )
    {
      v5 = v4;
      v4 = (_DWORD *)*v4;
    }
    else
    {
      v4 = (_DWORD *)v4[2];
    }
  }
  if ( v5 == v3 || *a3 < v5[3] )
  {
    result = a2;
    *a2 = v3;
  }
  else
  {
    result = a2;
    *a2 = v5;
  }
  return result;
}

/* ===== sub_62008F70 ===== */
/* 62008F70..62008FB3  67 B */
_DWORD *__thiscall sub_62008F70(void *this)
{
  _DWORD *v1; // edx
  _DWORD *result; // eax

  v1 = *(_DWORD **)(*(_DWORD *)this + 8);
  if ( v1 == (_DWORD *)dword_62030620 )
  {
    for ( result = *(_DWORD **)(*(_DWORD *)this + 4); *(_DWORD *)this == result[2]; result = (_DWORD *)result[1] )
      *(_DWORD *)this = result;
    if ( *(_DWORD **)(*(_DWORD *)this + 8) != result )
      *(_DWORD *)this = result;
  }
  else
  {
    for ( result = (_DWORD *)*v1; result != (_DWORD *)dword_62030620; result = (_DWORD *)*result )
      v1 = result;
    *(_DWORD *)this = v1;
  }
  return result;
}

/* ===== sub_62008FC0 ===== */
/* 62008FC0..6200905C  156 B */
int __thiscall sub_62008FC0(int this, const void *a2, unsigned int a3)
{
  int v4; // ecx
  char v5; // al
  int result; // eax
  unsigned int v7; // eax
  int v8; // ecx

  if ( a3 > 0xFFFFFFFD )
    std::_Xlen();
  v4 = *(_DWORD *)(this + 4);
  if ( v4 )
  {
    v5 = *(_BYTE *)(v4 - 1);
    if ( v5 )
    {
      if ( v5 != -1 )
      {
        if ( !a3 )
        {
          *(_BYTE *)(v4 - 1) = v5 - 1;
          *(_DWORD *)(this + 4) = 0;
          *(_DWORD *)(this + 8) = 0;
          *(_DWORD *)(this + 12) = 0;
          return this;
        }
        goto LABEL_13;
      }
    }
  }
  if ( !a3 )
  {
    std::string::_Tidy((_DWORD *)this, 1);
    return this;
  }
  v7 = *(_DWORD *)(this + 12);
  if ( v7 > 0x1F || v7 < a3 )
  {
    std::string::_Tidy((_DWORD *)this, 1);
LABEL_13:
    sub_62009060(a3);
  }
  qmemcpy(*(void **)(this + 4), a2, a3);
  result = this;
  v8 = *(_DWORD *)(this + 4);
  *(_DWORD *)(this + 8) = a3;
  *(_BYTE *)(a3 + v8) = 0;
  return result;
}

/* ===== sub_62009060 ===== */
/* 62009060..62009168  264 B */
_BYTE *__thiscall sub_62009060(int this, unsigned int a2)
{
  unsigned int v2; // esi
  size_t v4; // eax
  unsigned int v5; // eax
  int v6; // eax
  unsigned int v7; // edi
  _BYTE *v8; // ecx
  char v9; // al
  _BYTE *result; // eax
  int v11; // ecx
  _DWORD v12[4]; // [esp+0h] [ebp-24h] BYREF
  int v13; // [esp+10h] [ebp-14h]
  _DWORD *v14; // [esp+14h] [ebp-10h]
  int v15; // [esp+20h] [ebp-4h]
  _BYTE *v16; // [esp+2Ch] [ebp+8h]

  v2 = a2 | 0x1F;
  v14 = v12;
  v12[3] = this;
  v13 = a2 | 0x1F;
  if ( (a2 | 0x1F) > 0xFFFFFFFD )
  {
    v13 = a2;
    v2 = a2;
  }
  v4 = v2 + 2;
  v15 = 0;
  if ( (int)(v2 + 2) < 0 )
    v4 = 0;
  v16 = (_BYTE *)sub_6200DBE0(v4);
  v5 = *(_DWORD *)(this + 8);
  if ( v5 )
  {
    if ( v5 > v2 )
      v5 = v2;
    qmemcpy(v16 + 1, *(const void **)(this + 4), v5);
    v2 = v13;
  }
  v6 = *(_DWORD *)(this + 4);
  v7 = *(_DWORD *)(this + 8);
  if ( v6 )
  {
    v8 = (_BYTE *)(v6 - 1);
    v9 = *(_BYTE *)(v6 - 1);
    if ( !v9 || v9 == -1 )
      sub_6200DC70(v8);
    else
      *v8 = v9 - 1;
  }
  *(_DWORD *)(this + 8) = 0;
  result = v16 + 1;
  *(_DWORD *)(this + 4) = v16 + 1;
  *v16 = 0;
  *(_DWORD *)(this + 12) = v2;
  if ( v7 <= v2 )
    v2 = v7;
  v11 = *(_DWORD *)(this + 4);
  *(_DWORD *)(this + 8) = v2;
  *(_BYTE *)(v11 + v2) = 0;
  return result;
}

/* ===== sub_62009170 ===== */
/* 62009170..620091AB  59 B */
int __stdcall sub_62009170(void *a1)
{
  int result; // eax
  void *v2; // edi
  _DWORD *v3; // esi

  result = dword_6203061C;
  v2 = a1;
  v3 = a1;
  if ( a1 != (void *)dword_6203061C )
  {
    do
    {
      sub_62009170(v3[2]);
      v3 = (_DWORD *)*v3;
      sub_6200DC70(v2);
      result = dword_6203061C;
      v2 = v3;
    }
    while ( v3 != (_DWORD *)dword_6203061C );
  }
  return result;
}

/* ===== sub_620091B0 ===== */
/* 620091B0..62009415  613 B */
_DWORD *__thiscall sub_620091B0(_DWORD *this, _DWORD *a2, int a3, _DWORD *a4, _DWORD *a5)
{
  _DWORD *v6; // ebp
  _DWORD *v7; // eax
  int v8; // eax
  _DWORD *v9; // eax
  _DWORD *v10; // eax
  _DWORD *v11; // ecx
  _DWORD *v12; // esi
  _DWORD *v13; // edx
  int v14; // edx
  _DWORD *v15; // ecx
  int v16; // edx
  _DWORD *v17; // edx
  _DWORD *v18; // ecx
  _DWORD *v19; // edx
  int v20; // esi
  int v21; // esi
  _DWORD *v22; // esi
  _DWORD *v23; // ecx
  int v24; // edx
  int v25; // edx
  _DWORD *v26; // edx
  int v27; // esi
  _DWORD *v28; // esi
  _DWORD *result; // eax

  v6 = (_DWORD *)sub_6200DBE0(0x14u);
  v6[1] = a4;
  v6[4] = 0;
  *v6 = dword_6203061C;
  v6[2] = dword_6203061C;
  sub_6200A0C0(v6 + 3, a5);
  v7 = (_DWORD *)this[1];
  ++this[3];
  if ( a4 == v7 || a3 != dword_6203061C || *a5 < a4[3] )
  {
    *a4 = v6;
    v9 = (_DWORD *)this[1];
    if ( a4 == v9 )
    {
      v9[1] = v6;
      *(_DWORD *)(this[1] + 8) = v6;
    }
    else if ( a4 == (_DWORD *)*v9 )
    {
      *v9 = v6;
    }
  }
  else
  {
    a4[2] = v6;
    v8 = this[1];
    if ( a4 == *(_DWORD **)(v8 + 8) )
      *(_DWORD *)(v8 + 8) = v6;
  }
  v10 = v6;
  while ( v10 != *(_DWORD **)(this[1] + 4) )
  {
    v11 = (_DWORD *)v10[1];
    if ( v11[4] )
      break;
    v12 = (_DWORD *)v11[1];
    v13 = (_DWORD *)*v12;
    if ( v11 == (_DWORD *)*v12 )
    {
      v14 = v12[2];
      if ( *(_DWORD *)(v14 + 16) )
      {
        if ( v10 == (_DWORD *)v11[2] )
        {
          v10 = (_DWORD *)v10[1];
          v15 = (_DWORD *)v11[2];
          v10[2] = *v15;
          if ( *v15 != dword_6203061C )
            *(_DWORD *)(*v15 + 4) = v10;
          v15[1] = v10[1];
          v16 = this[1];
          if ( v10 == *(_DWORD **)(v16 + 4) )
          {
            *(_DWORD *)(v16 + 4) = v15;
          }
          else
          {
            v17 = (_DWORD *)v10[1];
            if ( v10 == (_DWORD *)*v17 )
              *v17 = v15;
            else
              v17[2] = v15;
          }
          *v15 = v10;
          v10[1] = v15;
        }
        *(_DWORD *)(v10[1] + 16) = 1;
        *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 16) = 0;
        v18 = *(_DWORD **)(v10[1] + 4);
        v19 = (_DWORD *)*v18;
        *v18 = *(_DWORD *)(*v18 + 8);
        v20 = v19[2];
        if ( v20 != dword_6203061C )
          *(_DWORD *)(v20 + 4) = v18;
        v19[1] = v18[1];
        v21 = this[1];
        if ( v18 == *(_DWORD **)(v21 + 4) )
        {
          *(_DWORD *)(v21 + 4) = v19;
          v19[2] = v18;
        }
        else
        {
          v22 = (_DWORD *)v18[1];
          if ( v18 == (_DWORD *)v22[2] )
            v22[2] = v19;
          else
            *v22 = v19;
          v19[2] = v18;
        }
LABEL_51:
        v18[1] = v19;
        continue;
      }
      v11[4] = 1;
      *(_DWORD *)(v14 + 16) = 1;
      *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 16) = 0;
      v10 = *(_DWORD **)(v10[1] + 4);
    }
    else
    {
      if ( v13[4] )
      {
        if ( v10 == (_DWORD *)*v11 )
        {
          v10 = (_DWORD *)v10[1];
          v23 = (_DWORD *)*v11;
          *v10 = v23[2];
          v24 = v23[2];
          if ( v24 != dword_6203061C )
            *(_DWORD *)(v24 + 4) = v10;
          v23[1] = v10[1];
          v25 = this[1];
          if ( v10 == *(_DWORD **)(v25 + 4) )
          {
            *(_DWORD *)(v25 + 4) = v23;
          }
          else
          {
            v26 = (_DWORD *)v10[1];
            if ( v10 == (_DWORD *)v26[2] )
              v26[2] = v23;
            else
              *v26 = v23;
          }
          v23[2] = v10;
          v10[1] = v23;
        }
        *(_DWORD *)(v10[1] + 16) = 1;
        *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 16) = 0;
        v18 = *(_DWORD **)(v10[1] + 4);
        v19 = (_DWORD *)v18[2];
        v18[2] = *v19;
        if ( *v19 != dword_6203061C )
          *(_DWORD *)(*v19 + 4) = v18;
        v19[1] = v18[1];
        v27 = this[1];
        if ( v18 == *(_DWORD **)(v27 + 4) )
        {
          *(_DWORD *)(v27 + 4) = v19;
        }
        else
        {
          v28 = (_DWORD *)v18[1];
          if ( v18 == (_DWORD *)*v28 )
            *v28 = v19;
          else
            v28[2] = v19;
        }
        *v19 = v18;
        goto LABEL_51;
      }
      v11[4] = 1;
      v13[4] = 1;
      *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 16) = 0;
      v10 = *(_DWORD **)(v10[1] + 4);
    }
  }
  *(_DWORD *)(*(_DWORD *)(this[1] + 4) + 16) = 1;
  result = a2;
  *a2 = v6;
  return result;
}

/* ===== sub_62009420 ===== */
/* 62009420..6200945D  61 B */
_DWORD *__thiscall sub_62009420(_DWORD *this, _DWORD *a2, int a3)
{
  _DWORD *v3; // ecx
  _DWORD *v4; // eax
  _DWORD *result; // eax

  v3 = (_DWORD *)this[1];
  v4 = (_DWORD *)v3[1];
  if ( v4 == (_DWORD *)dword_62030630 )
  {
    result = a2;
    *a2 = v3;
  }
  else
  {
    do
    {
      if ( v4[4] >= *(_DWORD *)(a3 + 4) )
      {
        v3 = v4;
        v4 = (_DWORD *)*v4;
      }
      else
      {
        v4 = (_DWORD *)v4[2];
      }
    }
    while ( v4 != (_DWORD *)dword_62030630 );
    result = a2;
    *a2 = v3;
  }
  return result;
}

/* ===== sub_62009460 ===== */
/* 62009460..6200949B  59 B */
int __stdcall sub_62009460(void *a1)
{
  int result; // eax
  void *v2; // edi
  _DWORD *v3; // esi

  result = dword_62030630;
  v2 = a1;
  v3 = a1;
  if ( a1 != (void *)dword_62030630 )
  {
    do
    {
      sub_62009460(v3[2]);
      v3 = (_DWORD *)*v3;
      sub_6200DC70(v2);
      result = dword_62030630;
      v2 = v3;
    }
    while ( v3 != (_DWORD *)dword_62030630 );
  }
  return result;
}

/* ===== sub_620094A0 ===== */
/* 620094A0..62009531  145 B */
_DWORD *__thiscall sub_620094A0(_DWORD *this)
{
  _DWORD *v2; // esi
  void *v3; // ebx
  int v4; // esi
  _DWORD *result; // eax
  _BYTE v6[4]; // [esp+10h] [ebp-4h] BYREF

  v2 = (_DWORD *)sub_6200DBE0(0x1Cu);
  v2[1] = 0;
  v2[6] = 1;
  v3 = v2;
  std::_Lockit::_Lockit((std::_Lockit *)v6);
  if ( !dword_62030630 )
  {
    dword_62030630 = (int)v2;
    *v2 = 0;
    v3 = 0;
    *(_DWORD *)(dword_62030630 + 8) = 0;
  }
  ++dword_6203062C;
  std::_Lockit::~_Lockit((std::_Lockit *)v6);
  if ( v3 )
    sub_6200DC70(v3);
  v4 = dword_62030630;
  result = (_DWORD *)sub_6200DBE0(0x1Cu);
  result[1] = v4;
  result[6] = 0;
  this[1] = result;
  this[3] = 0;
  *result = result;
  *(_DWORD *)(this[1] + 8) = this[1];
  return result;
}

/* ===== sub_62009540 ===== */
/* 62009540..620097A6  614 B */
_DWORD *__thiscall sub_62009540(_DWORD *this, _DWORD *a2, int a3, _DWORD *a4, int a5)
{
  _DWORD *v6; // ebp
  _DWORD *v7; // eax
  int v8; // eax
  _DWORD *v9; // eax
  _DWORD *v10; // eax
  _DWORD *v11; // ecx
  _DWORD *v12; // esi
  _DWORD *v13; // edx
  int v14; // edx
  _DWORD *v15; // ecx
  int v16; // edx
  _DWORD *v17; // edx
  _DWORD *v18; // ecx
  _DWORD *v19; // edx
  int v20; // esi
  int v21; // esi
  _DWORD *v22; // esi
  _DWORD *v23; // ecx
  int v24; // edx
  int v25; // edx
  _DWORD *v26; // edx
  int v27; // esi
  _DWORD *v28; // esi
  _DWORD *result; // eax

  v6 = (_DWORD *)sub_6200DBE0(0x1Cu);
  v6[1] = a4;
  v6[6] = 0;
  *v6 = dword_62030630;
  v6[2] = dword_62030630;
  sub_6200A0E0(v6 + 3, a5);
  v7 = (_DWORD *)this[1];
  ++this[3];
  if ( a4 == v7 || a3 != dword_62030630 || *(_DWORD *)(a5 + 4) < a4[4] )
  {
    *a4 = v6;
    v9 = (_DWORD *)this[1];
    if ( a4 == v9 )
    {
      v9[1] = v6;
      *(_DWORD *)(this[1] + 8) = v6;
    }
    else if ( a4 == (_DWORD *)*v9 )
    {
      *v9 = v6;
    }
  }
  else
  {
    a4[2] = v6;
    v8 = this[1];
    if ( a4 == *(_DWORD **)(v8 + 8) )
      *(_DWORD *)(v8 + 8) = v6;
  }
  v10 = v6;
  while ( v10 != *(_DWORD **)(this[1] + 4) )
  {
    v11 = (_DWORD *)v10[1];
    if ( v11[6] )
      break;
    v12 = (_DWORD *)v11[1];
    v13 = (_DWORD *)*v12;
    if ( v11 == (_DWORD *)*v12 )
    {
      v14 = v12[2];
      if ( *(_DWORD *)(v14 + 24) )
      {
        if ( v10 == (_DWORD *)v11[2] )
        {
          v10 = (_DWORD *)v10[1];
          v15 = (_DWORD *)v11[2];
          v10[2] = *v15;
          if ( *v15 != dword_62030630 )
            *(_DWORD *)(*v15 + 4) = v10;
          v15[1] = v10[1];
          v16 = this[1];
          if ( v10 == *(_DWORD **)(v16 + 4) )
          {
            *(_DWORD *)(v16 + 4) = v15;
          }
          else
          {
            v17 = (_DWORD *)v10[1];
            if ( v10 == (_DWORD *)*v17 )
              *v17 = v15;
            else
              v17[2] = v15;
          }
          *v15 = v10;
          v10[1] = v15;
        }
        *(_DWORD *)(v10[1] + 24) = 1;
        *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 24) = 0;
        v18 = *(_DWORD **)(v10[1] + 4);
        v19 = (_DWORD *)*v18;
        *v18 = *(_DWORD *)(*v18 + 8);
        v20 = v19[2];
        if ( v20 != dword_62030630 )
          *(_DWORD *)(v20 + 4) = v18;
        v19[1] = v18[1];
        v21 = this[1];
        if ( v18 == *(_DWORD **)(v21 + 4) )
        {
          *(_DWORD *)(v21 + 4) = v19;
          v19[2] = v18;
        }
        else
        {
          v22 = (_DWORD *)v18[1];
          if ( v18 == (_DWORD *)v22[2] )
            v22[2] = v19;
          else
            *v22 = v19;
          v19[2] = v18;
        }
LABEL_51:
        v18[1] = v19;
        continue;
      }
      v11[6] = 1;
      *(_DWORD *)(v14 + 24) = 1;
      *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 24) = 0;
      v10 = *(_DWORD **)(v10[1] + 4);
    }
    else
    {
      if ( v13[6] )
      {
        if ( v10 == (_DWORD *)*v11 )
        {
          v10 = (_DWORD *)v10[1];
          v23 = (_DWORD *)*v11;
          *v10 = v23[2];
          v24 = v23[2];
          if ( v24 != dword_62030630 )
            *(_DWORD *)(v24 + 4) = v10;
          v23[1] = v10[1];
          v25 = this[1];
          if ( v10 == *(_DWORD **)(v25 + 4) )
          {
            *(_DWORD *)(v25 + 4) = v23;
          }
          else
          {
            v26 = (_DWORD *)v10[1];
            if ( v10 == (_DWORD *)v26[2] )
              v26[2] = v23;
            else
              *v26 = v23;
          }
          v23[2] = v10;
          v10[1] = v23;
        }
        *(_DWORD *)(v10[1] + 24) = 1;
        *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 24) = 0;
        v18 = *(_DWORD **)(v10[1] + 4);
        v19 = (_DWORD *)v18[2];
        v18[2] = *v19;
        if ( *v19 != dword_62030630 )
          *(_DWORD *)(*v19 + 4) = v18;
        v19[1] = v18[1];
        v27 = this[1];
        if ( v18 == *(_DWORD **)(v27 + 4) )
        {
          *(_DWORD *)(v27 + 4) = v19;
        }
        else
        {
          v28 = (_DWORD *)v18[1];
          if ( v18 == (_DWORD *)*v28 )
            *v28 = v19;
          else
            v28[2] = v19;
        }
        *v19 = v18;
        goto LABEL_51;
      }
      v11[6] = 1;
      v13[6] = 1;
      *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 24) = 0;
      v10 = *(_DWORD **)(v10[1] + 4);
    }
  }
  *(_DWORD *)(*(_DWORD *)(this[1] + 4) + 24) = 1;
  result = a2;
  *a2 = v6;
  return result;
}

/* ===== sub_620097B0 ===== */
/* 620097B0..62009802  82 B */
_DWORD *__thiscall sub_620097B0(_DWORD *this, int a2)
{
  _DWORD *result; // eax
  int v3; // ecx
  _DWORD *v4; // ecx

  result = *(_DWORD **)(a2 + 8);
  *(_DWORD *)(a2 + 8) = *result;
  if ( *result != dword_62030630 )
    *(_DWORD *)(*result + 4) = a2;
  result[1] = *(_DWORD *)(a2 + 4);
  v3 = this[1];
  if ( a2 == *(_DWORD *)(v3 + 4) )
  {
    *(_DWORD *)(v3 + 4) = result;
    *result = a2;
    *(_DWORD *)(a2 + 4) = result;
  }
  else
  {
    v4 = *(_DWORD **)(a2 + 4);
    if ( a2 == *v4 )
      *v4 = result;
    else
      v4[2] = result;
    *result = a2;
    *(_DWORD *)(a2 + 4) = result;
  }
  return result;
}

/* ===== sub_62009810 ===== */
/* 62009810..62009866  86 B */
int __thiscall sub_62009810(_DWORD *this, _DWORD *a2)
{
  int result; // eax
  int v3; // esi
  int v4; // ecx
  _DWORD *v5; // ecx

  result = *a2;
  *a2 = *(_DWORD *)(*a2 + 8);
  v3 = *(_DWORD *)(result + 8);
  if ( v3 != dword_62030630 )
    *(_DWORD *)(v3 + 4) = a2;
  *(_DWORD *)(result + 4) = a2[1];
  v4 = this[1];
  if ( a2 == *(_DWORD **)(v4 + 4) )
  {
    *(_DWORD *)(v4 + 4) = result;
    *(_DWORD *)(result + 8) = a2;
    a2[1] = result;
  }
  else
  {
    v5 = (_DWORD *)a2[1];
    if ( a2 == (_DWORD *)v5[2] )
      v5[2] = result;
    else
      *v5 = result;
    *(_DWORD *)(result + 8) = a2;
    a2[1] = result;
  }
  return result;
}

/* ===== sub_62009870 ===== */
/* 62009870..6200993E  206 B */
_DWORD *__thiscall sub_62009870(_DWORD *this, _DWORD *a2, _DWORD *a3, _DWORD *a4)
{
  _DWORD *v4; // ebp
  _DWORD *v5; // esi
  _DWORD *v7; // eax
  _DWORD *v8; // ebx
  int v9; // eax
  _DWORD *j; // esi
  _DWORD *v11; // eax
  _DWORD *result; // eax
  _DWORD *v13; // ebx
  int i; // eax

  v4 = a4;
  v5 = a3;
  if ( !this[3] || (v7 = (_DWORD *)this[1], a3 != (_DWORD *)*v7) || a4 != v7 )
  {
    if ( a3 == a4 )
    {
LABEL_15:
      result = a2;
      *a2 = v5;
      return result;
    }
    while ( 1 )
    {
      v13 = v5;
      if ( v5[2] == dword_62030620 )
      {
        for ( i = v5[1]; v5 == *(_DWORD **)(i + 8); i = *(_DWORD *)(i + 4) )
          v5 = (_DWORD *)i;
        if ( v5[2] == i )
          goto LABEL_14;
      }
      else
      {
        i = sub_62009C10(v5[2]);
      }
      v5 = (_DWORD *)i;
LABEL_14:
      sub_62008B00(this, &a4, v13);
      if ( v5 == v4 )
        goto LABEL_15;
    }
  }
  v8 = (_DWORD *)v7[1];
  v9 = dword_62030620;
  for ( j = v8; j != (_DWORD *)dword_62030620; v8 = j )
  {
    sub_62009DA0(j[2]);
    j = (_DWORD *)*j;
    sub_6200DC70(v8);
    v9 = dword_62030620;
  }
  *(_DWORD *)(this[1] + 4) = v9;
  v11 = (_DWORD *)this[1];
  this[3] = 0;
  *v11 = v11;
  *(_DWORD *)(this[1] + 8) = this[1];
  result = a2;
  *a2 = *(_DWORD *)this[1];
  return result;
}

/* ===== sub_62009940 ===== */
/* 62009940..62009BA5  613 B */
_DWORD *__thiscall sub_62009940(_DWORD *this, _DWORD *a2, int a3, _DWORD *a4, _DWORD *a5)
{
  _DWORD *v6; // ebp
  _DWORD *v7; // eax
  int v8; // eax
  _DWORD *v9; // eax
  _DWORD *v10; // eax
  _DWORD *v11; // ecx
  _DWORD *v12; // esi
  _DWORD *v13; // edx
  int v14; // edx
  _DWORD *v15; // ecx
  int v16; // edx
  _DWORD *v17; // edx
  _DWORD *v18; // ecx
  _DWORD *v19; // edx
  int v20; // esi
  int v21; // esi
  _DWORD *v22; // esi
  _DWORD *v23; // ecx
  int v24; // edx
  int v25; // edx
  _DWORD *v26; // edx
  int v27; // esi
  _DWORD *v28; // esi
  _DWORD *result; // eax

  v6 = (_DWORD *)sub_6200DBE0(0x18u);
  v6[1] = a4;
  v6[5] = 0;
  *v6 = dword_62030620;
  v6[2] = dword_62030620;
  sub_6200A100(v6 + 3, a5);
  v7 = (_DWORD *)this[1];
  ++this[3];
  if ( a4 == v7 || a3 != dword_62030620 || *a5 < a4[3] )
  {
    *a4 = v6;
    v9 = (_DWORD *)this[1];
    if ( a4 == v9 )
    {
      v9[1] = v6;
      *(_DWORD *)(this[1] + 8) = v6;
    }
    else if ( a4 == (_DWORD *)*v9 )
    {
      *v9 = v6;
    }
  }
  else
  {
    a4[2] = v6;
    v8 = this[1];
    if ( a4 == *(_DWORD **)(v8 + 8) )
      *(_DWORD *)(v8 + 8) = v6;
  }
  v10 = v6;
  while ( v10 != *(_DWORD **)(this[1] + 4) )
  {
    v11 = (_DWORD *)v10[1];
    if ( v11[5] )
      break;
    v12 = (_DWORD *)v11[1];
    v13 = (_DWORD *)*v12;
    if ( v11 == (_DWORD *)*v12 )
    {
      v14 = v12[2];
      if ( *(_DWORD *)(v14 + 20) )
      {
        if ( v10 == (_DWORD *)v11[2] )
        {
          v10 = (_DWORD *)v10[1];
          v15 = (_DWORD *)v11[2];
          v10[2] = *v15;
          if ( *v15 != dword_62030620 )
            *(_DWORD *)(*v15 + 4) = v10;
          v15[1] = v10[1];
          v16 = this[1];
          if ( v10 == *(_DWORD **)(v16 + 4) )
          {
            *(_DWORD *)(v16 + 4) = v15;
          }
          else
          {
            v17 = (_DWORD *)v10[1];
            if ( v10 == (_DWORD *)*v17 )
              *v17 = v15;
            else
              v17[2] = v15;
          }
          *v15 = v10;
          v10[1] = v15;
        }
        *(_DWORD *)(v10[1] + 20) = 1;
        *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 20) = 0;
        v18 = *(_DWORD **)(v10[1] + 4);
        v19 = (_DWORD *)*v18;
        *v18 = *(_DWORD *)(*v18 + 8);
        v20 = v19[2];
        if ( v20 != dword_62030620 )
          *(_DWORD *)(v20 + 4) = v18;
        v19[1] = v18[1];
        v21 = this[1];
        if ( v18 == *(_DWORD **)(v21 + 4) )
        {
          *(_DWORD *)(v21 + 4) = v19;
          v19[2] = v18;
        }
        else
        {
          v22 = (_DWORD *)v18[1];
          if ( v18 == (_DWORD *)v22[2] )
            v22[2] = v19;
          else
            *v22 = v19;
          v19[2] = v18;
        }
LABEL_51:
        v18[1] = v19;
        continue;
      }
      v11[5] = 1;
      *(_DWORD *)(v14 + 20) = 1;
      *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 20) = 0;
      v10 = *(_DWORD **)(v10[1] + 4);
    }
    else
    {
      if ( v13[5] )
      {
        if ( v10 == (_DWORD *)*v11 )
        {
          v10 = (_DWORD *)v10[1];
          v23 = (_DWORD *)*v11;
          *v10 = v23[2];
          v24 = v23[2];
          if ( v24 != dword_62030620 )
            *(_DWORD *)(v24 + 4) = v10;
          v23[1] = v10[1];
          v25 = this[1];
          if ( v10 == *(_DWORD **)(v25 + 4) )
          {
            *(_DWORD *)(v25 + 4) = v23;
          }
          else
          {
            v26 = (_DWORD *)v10[1];
            if ( v10 == (_DWORD *)v26[2] )
              v26[2] = v23;
            else
              *v26 = v23;
          }
          v23[2] = v10;
          v10[1] = v23;
        }
        *(_DWORD *)(v10[1] + 20) = 1;
        *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 20) = 0;
        v18 = *(_DWORD **)(v10[1] + 4);
        v19 = (_DWORD *)v18[2];
        v18[2] = *v19;
        if ( *v19 != dword_62030620 )
          *(_DWORD *)(*v19 + 4) = v18;
        v19[1] = v18[1];
        v27 = this[1];
        if ( v18 == *(_DWORD **)(v27 + 4) )
        {
          *(_DWORD *)(v27 + 4) = v19;
        }
        else
        {
          v28 = (_DWORD *)v18[1];
          if ( v18 == (_DWORD *)*v28 )
            *v28 = v19;
          else
            v28[2] = v19;
        }
        *v19 = v18;
        goto LABEL_51;
      }
      v11[5] = 1;
      v13[5] = 1;
      *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 20) = 0;
      v10 = *(_DWORD **)(v10[1] + 4);
    }
  }
  *(_DWORD *)(*(_DWORD *)(this[1] + 4) + 20) = 1;
  result = a2;
  *a2 = v6;
  return result;
}

/* ===== sub_62009BB0 ===== */
/* 62009BB0..62009C02  82 B */
_DWORD *__thiscall sub_62009BB0(_DWORD *this, int a2)
{
  _DWORD *result; // eax
  int v3; // ecx
  _DWORD *v4; // ecx

  result = *(_DWORD **)(a2 + 8);
  *(_DWORD *)(a2 + 8) = *result;
  if ( *result != dword_62030620 )
    *(_DWORD *)(*result + 4) = a2;
  result[1] = *(_DWORD *)(a2 + 4);
  v3 = this[1];
  if ( a2 == *(_DWORD *)(v3 + 4) )
  {
    *(_DWORD *)(v3 + 4) = result;
    *result = a2;
    *(_DWORD *)(a2 + 4) = result;
  }
  else
  {
    v4 = *(_DWORD **)(a2 + 4);
    if ( a2 == *v4 )
      *v4 = result;
    else
      v4[2] = result;
    *result = a2;
    *(_DWORD *)(a2 + 4) = result;
  }
  return result;
}

/* ===== sub_62009C10 ===== */
/* 62009C10..62009C29  25 B */
_DWORD *__cdecl sub_62009C10(_DWORD **a1)
{
  _DWORD *result; // eax
  _DWORD *i; // ecx

  result = a1;
  for ( i = *a1; i != (_DWORD *)dword_62030620; i = (_DWORD *)*i )
    result = i;
  return result;
}

/* ===== sub_62009C30 ===== */
/* 62009C30..62009C86  86 B */
int __thiscall sub_62009C30(_DWORD *this, _DWORD *a2)
{
  int result; // eax
  int v3; // esi
  int v4; // ecx
  _DWORD *v5; // ecx

  result = *a2;
  *a2 = *(_DWORD *)(*a2 + 8);
  v3 = *(_DWORD *)(result + 8);
  if ( v3 != dword_62030620 )
    *(_DWORD *)(v3 + 4) = a2;
  *(_DWORD *)(result + 4) = a2[1];
  v4 = this[1];
  if ( a2 == *(_DWORD **)(v4 + 4) )
  {
    *(_DWORD *)(v4 + 4) = result;
    *(_DWORD *)(result + 8) = a2;
    a2[1] = result;
  }
  else
  {
    v5 = (_DWORD *)a2[1];
    if ( a2 == (_DWORD *)v5[2] )
      v5[2] = result;
    else
      *v5 = result;
    *(_DWORD *)(result + 8) = a2;
    a2[1] = result;
  }
  return result;
}

/* ===== sub_62009C90 ===== */
/* 62009C90..62009CBD  45 B */
_DWORD *__thiscall sub_62009C90(_DWORD *this, _DWORD *a2)
{
  _DWORD *result; // eax
  _DWORD *v3; // ecx

  result = (_DWORD *)this[1];
  v3 = (_DWORD *)result[1];
  while ( v3 != (_DWORD *)dword_6203061C )
  {
    if ( v3[3] >= *a2 )
    {
      result = v3;
      v3 = (_DWORD *)*v3;
    }
    else
    {
      v3 = (_DWORD *)v3[2];
    }
  }
  return result;
}

/* ===== sub_62009CC0 ===== */
/* 62009CC0..62009D11  81 B */
_DWORD *__thiscall sub_62009CC0(void *this)
{
  _DWORD *v1; // eax
  _DWORD *result; // eax
  _DWORD *v3; // edx

  v1 = *(_DWORD **)this;
  if ( *(_DWORD *)(*(_DWORD *)this + 16) || *(_DWORD **)(v1[1] + 4) != v1 )
  {
    v3 = (_DWORD *)*v1;
    if ( *v1 == dword_6203061C )
    {
      for ( result = (_DWORD *)v1[1]; *(_DWORD *)this == *result; result = (_DWORD *)result[1] )
        *(_DWORD *)this = result;
      *(_DWORD *)this = result;
    }
    else
    {
      for ( result = (_DWORD *)v3[2]; result != (_DWORD *)dword_6203061C; result = (_DWORD *)result[2] )
        v3 = result;
      *(_DWORD *)this = v3;
    }
  }
  else
  {
    result = (_DWORD *)v1[2];
    *(_DWORD *)this = result;
  }
  return result;
}

/* ===== sub_62009D20 ===== */
/* 62009D20..62009D3B  27 B */
int __stdcall sub_62009D20(int a1, int a2)
{
  int result; // eax

  result = sub_6200DBE0(0x1Cu);
  *(_DWORD *)(result + 4) = a1;
  *(_DWORD *)(result + 24) = a2;
  return result;
}

/* ===== sub_62009D40 ===== */
/* 62009D40..62009D91  81 B */
_DWORD *__thiscall sub_62009D40(void *this)
{
  _DWORD *v1; // eax
  _DWORD *result; // eax
  _DWORD *v3; // edx

  v1 = *(_DWORD **)this;
  if ( *(_DWORD *)(*(_DWORD *)this + 24) || *(_DWORD **)(v1[1] + 4) != v1 )
  {
    v3 = (_DWORD *)*v1;
    if ( *v1 == dword_62030630 )
    {
      for ( result = (_DWORD *)v1[1]; *(_DWORD *)this == *result; result = (_DWORD *)result[1] )
        *(_DWORD *)this = result;
      *(_DWORD *)this = result;
    }
    else
    {
      for ( result = (_DWORD *)v3[2]; result != (_DWORD *)dword_62030630; result = (_DWORD *)result[2] )
        v3 = result;
      *(_DWORD *)this = v3;
    }
  }
  else
  {
    result = (_DWORD *)v1[2];
    *(_DWORD *)this = result;
  }
  return result;
}

/* ===== sub_62009DA0 ===== */
/* 62009DA0..62009DDB  59 B */
int __stdcall sub_62009DA0(void *a1)
{
  int result; // eax
  void *v2; // edi
  _DWORD *v3; // esi

  result = dword_62030620;
  v2 = a1;
  v3 = a1;
  if ( a1 != (void *)dword_62030620 )
  {
    do
    {
      sub_62009DA0(v3[2]);
      v3 = (_DWORD *)*v3;
      sub_6200DC70(v2);
      result = dword_62030620;
      v2 = v3;
    }
    while ( v3 != (_DWORD *)dword_62030620 );
  }
  return result;
}

/* ===== sub_62009DE0 ===== */
/* 62009DE0..62009DFB  27 B */
int __stdcall sub_62009DE0(int a1, int a2)
{
  int result; // eax

  result = sub_6200DBE0(0x18u);
  *(_DWORD *)(result + 4) = a1;
  *(_DWORD *)(result + 20) = a2;
  return result;
}

/* ===== sub_62009E00 ===== */
/* 62009E00..62009E51  81 B */
_DWORD *__thiscall sub_62009E00(void *this)
{
  _DWORD *v1; // eax
  _DWORD *result; // eax
  _DWORD *v3; // edx

  v1 = *(_DWORD **)this;
  if ( *(_DWORD *)(*(_DWORD *)this + 20) || *(_DWORD **)(v1[1] + 4) != v1 )
  {
    v3 = (_DWORD *)*v1;
    if ( *v1 == dword_62030620 )
    {
      for ( result = (_DWORD *)v1[1]; *(_DWORD *)this == *result; result = (_DWORD *)result[1] )
        *(_DWORD *)this = result;
      *(_DWORD *)this = result;
    }
    else
    {
      for ( result = (_DWORD *)v3[2]; result != (_DWORD *)dword_62030620; result = (_DWORD *)result[2] )
        v3 = result;
      *(_DWORD *)this = v3;
    }
  }
  else
  {
    result = (_DWORD *)v1[2];
    *(_DWORD *)this = result;
  }
  return result;
}

/* ===== sub_62009E60 ===== */
/* 62009E60..62009EA3  67 B */
_DWORD *__thiscall sub_62009E60(void *this)
{
  _DWORD *v1; // edx
  _DWORD *result; // eax

  v1 = *(_DWORD **)(*(_DWORD *)this + 8);
  if ( v1 == (_DWORD *)dword_6203061C )
  {
    for ( result = *(_DWORD **)(*(_DWORD *)this + 4); *(_DWORD *)this == result[2]; result = (_DWORD *)result[1] )
      *(_DWORD *)this = result;
    if ( *(_DWORD **)(*(_DWORD *)this + 8) != result )
      *(_DWORD *)this = result;
  }
  else
  {
    for ( result = (_DWORD *)*v1; result != (_DWORD *)dword_6203061C; result = (_DWORD *)*result )
      v1 = result;
    *(_DWORD *)this = v1;
  }
  return result;
}

/* ===== sub_62009EB0 ===== */
/* 62009EB0..62009EF3  67 B */
_DWORD *__thiscall sub_62009EB0(void *this)
{
  _DWORD *v1; // edx
  _DWORD *result; // eax

  v1 = *(_DWORD **)(*(_DWORD *)this + 8);
  if ( v1 == (_DWORD *)dword_62030630 )
  {
    for ( result = *(_DWORD **)(*(_DWORD *)this + 4); *(_DWORD *)this == result[2]; result = (_DWORD *)result[1] )
      *(_DWORD *)this = result;
    if ( *(_DWORD **)(*(_DWORD *)this + 8) != result )
      *(_DWORD *)this = result;
  }
  else
  {
    for ( result = (_DWORD *)*v1; result != (_DWORD *)dword_62030630; result = (_DWORD *)*result )
      v1 = result;
    *(_DWORD *)this = v1;
  }
  return result;
}

/* ===== sub_62009F00 ===== */
/* 62009F00..6200A03D  317 B */
void *__thiscall sub_62009F00(void *this)
{
  int v2; // esi
  _DWORD *v3; // edi
  void *v4; // ebp
  int v5; // edi
  _DWORD *v6; // eax
  void *v7; // edi
  void *result; // eax
  char v9; // [esp+Bh] [ebp-19h]
  char v10[4]; // [esp+Ch] [ebp-18h] BYREF
  void *v11; // [esp+10h] [ebp-14h]
  int v12; // [esp+14h] [ebp-10h]
  int v13; // [esp+20h] [ebp-4h]

  v11 = this;
  if ( InterlockedIncrement(&dword_6202B2C4) )
    return this;
  InterlockedIncrement(&dword_6202B2C4);
  v2 = sub_6200DBE0(0x10u);
  v12 = v2;
  v13 = 0;
  if ( v2 )
  {
    *(_BYTE *)v2 = v9;
    *(_BYTE *)(v2 + 1) = v9;
    *(_BYTE *)(v2 + 8) = 0;
    v3 = (_DWORD *)sub_6200DBE0(0x18u);
    v4 = v3;
    v3[1] = 0;
    v3[5] = 1;
    std::_Lockit::_Lockit((std::_Lockit *)v10);
    if ( !dword_62030620 )
    {
      dword_62030620 = (int)v3;
      *v3 = 0;
      v4 = 0;
      *(_DWORD *)(dword_62030620 + 8) = 0;
    }
    ++dword_62030624;
    std::_Lockit::~_Lockit((std::_Lockit *)v10);
    if ( v4 )
      sub_6200DC70(v4);
    v5 = dword_62030620;
    v6 = (_DWORD *)sub_6200DBE0(0x18u);
    v6[1] = v5;
    v7 = v11;
    v6[5] = 0;
    *(_DWORD *)(v2 + 4) = v6;
    *(_DWORD *)(v2 + 12) = 0;
    *v6 = v6;
    *(_DWORD *)(*(_DWORD *)(v2 + 4) + 8) = *(_DWORD *)(v2 + 4);
    result = v7;
    dword_62030628 = v2;
  }
  else
  {
    result = this;
    dword_62030628 = 0;
  }
  return result;
}

/* ===== sub_6200A080 ===== */
/* 6200A080..6200A0BA  58 B */
_DWORD *__cdecl sub_6200A080(_DWORD *a1, _DWORD *a2, _DWORD *a3)
{
  _DWORD *v3; // ecx
  _DWORD *result; // eax
  _DWORD *v5; // esi
  _DWORD *v6; // edi

  v3 = a1;
  if ( a1 == a2 )
    return a3;
  result = a3;
  do
  {
    v5 = v3;
    v6 = result;
    v3 += 3;
    result += 3;
    *v6 = *v5;
    v6[1] = v5[1];
    v6[2] = v5[2];
  }
  while ( v3 != a2 );
  return result;
}

/* ===== sub_6200A0C0 ===== */
/* 6200A0C0..6200A0D1  17 B */
_DWORD *__cdecl sub_6200A0C0(_DWORD *a1, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a1;
  if ( a1 )
    *a1 = *a2;
  return result;
}

/* ===== sub_6200A0E0 ===== */
/* 6200A0E0..6200A0FD  29 B */
_DWORD *__cdecl sub_6200A0E0(_DWORD *a1, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a1;
  if ( a1 )
  {
    *a1 = *a2;
    a1[1] = a2[1];
    a1[2] = a2[2];
  }
  return result;
}

/* ===== sub_6200A100 ===== */
/* 6200A100..6200A117  23 B */
_DWORD *__cdecl sub_6200A100(_DWORD *a1, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a1;
  if ( a1 )
  {
    *a1 = *a2;
    a1[1] = a2[1];
  }
  return result;
}

/* ===== sub_6200A120 ===== */
/* 6200A120..6200A20A  234 B */
void __thiscall sub_6200A120(int this)
{
  _DWORD *v2; // edi
  int v3; // ecx
  _DWORD *v4; // eax
  void **i; // ebx
  int v6; // eax
  void **v7; // edi
  _DWORD *v8; // eax
  _DWORD *v9; // ebx
  void *v10; // esi
  _DWORD *v11; // [esp+10h] [ebp-Ch] BYREF
  int v12; // [esp+14h] [ebp-8h] BYREF
  int v13; // [esp+18h] [ebp-4h] BYREF

  v2 = *(_DWORD **)(this + 4);
  v3 = *(_DWORD *)(this + 12);
  v4 = (_DWORD *)*v2;
  v11 = (_DWORD *)*v2;
  if ( v3 )
  {
    v6 = dword_62030620;
    v7 = (void **)v2[1];
    for ( i = v7; v7 != (void **)dword_62030620; i = v7 )
    {
      sub_62009DA0(v7[2]);
      v7 = (void **)*v7;
      sub_6200DC70(i);
      v6 = dword_62030620;
    }
    *(_DWORD *)(*(_DWORD *)(this + 4) + 4) = v6;
    v8 = *(_DWORD **)(this + 4);
    *(_DWORD *)(this + 12) = 0;
    *v8 = v8;
    *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = *(_DWORD *)(this + 4);
    sub_620088B0((_DWORD **)this, &v12);
  }
  else if ( v4 != v2 )
  {
    do
    {
      v9 = v4;
      sub_62008F70(&v11);
      sub_62008B00((_DWORD *)this, &v13, v9);
      v4 = v11;
    }
    while ( v11 != v2 );
  }
  sub_6200DC70(*(LPVOID *)(this + 4));
  *(_DWORD *)(this + 4) = 0;
  *(_DWORD *)(this + 12) = 0;
  v10 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&v11);
  if ( !--dword_62030624 )
  {
    v10 = (void *)dword_62030620;
    dword_62030620 = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&v11);
  if ( v10 )
    sub_6200DC70(v10);
}

/* ===== sub_6200A210 ===== */
/* 6200A210..6200A2B8  168 B */
_BYTE *__thiscall sub_6200A210(_BYTE *this, _BYTE *a2, _BYTE *a3)
{
  _DWORD *v4; // edi
  void *v5; // ebp
  int v6; // edi
  _DWORD *v7; // eax

  *this = *a3;
  this[1] = *a2;
  this[8] = 0;
  v4 = (_DWORD *)sub_6200DBE0(0x18u);
  v5 = v4;
  v4[1] = 0;
  v4[5] = 1;
  std::_Lockit::_Lockit((std::_Lockit *)&a3);
  if ( !dword_62030620 )
  {
    dword_62030620 = (int)v4;
    *v4 = 0;
    v5 = 0;
    *(_DWORD *)(dword_62030620 + 8) = 0;
  }
  ++dword_62030624;
  std::_Lockit::~_Lockit((std::_Lockit *)&a3);
  if ( v5 )
    sub_6200DC70(v5);
  v6 = dword_62030620;
  v7 = (_DWORD *)sub_6200DBE0(0x18u);
  v7[1] = v6;
  v7[5] = 0;
  *((_DWORD *)this + 1) = v7;
  *((_DWORD *)this + 3) = 0;
  *v7 = v7;
  *(_DWORD *)(*((_DWORD *)this + 1) + 8) = *((_DWORD *)this + 1);
  return this;
}

/* ===== sub_6200A2C0 ===== */
/* 6200A2C0..6200A39E  222 B */
void __thiscall sub_6200A2C0(int this)
{
  _DWORD *v2; // edi
  int v3; // ecx
  _DWORD *v4; // eax
  void **i; // ebx
  int v6; // eax
  void **v7; // edi
  _DWORD *v8; // eax
  _DWORD *v9; // ebx
  void *v10; // esi
  _DWORD *v11; // [esp+10h] [ebp-8h] BYREF
  int v12; // [esp+14h] [ebp-4h] BYREF

  v2 = *(_DWORD **)(this + 4);
  v3 = *(_DWORD *)(this + 12);
  v4 = (_DWORD *)*v2;
  v11 = (_DWORD *)*v2;
  if ( v3 )
  {
    v6 = dword_62030620;
    v7 = (void **)v2[1];
    for ( i = v7; v7 != (void **)dword_62030620; i = v7 )
    {
      sub_62009DA0(v7[2]);
      v7 = (void **)*v7;
      sub_6200DC70(i);
      v6 = dword_62030620;
    }
    *(_DWORD *)(*(_DWORD *)(this + 4) + 4) = v6;
    v8 = *(_DWORD **)(this + 4);
    *(_DWORD *)(this + 12) = 0;
    *v8 = v8;
    *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = *(_DWORD *)(this + 4);
  }
  else if ( v4 != v2 )
  {
    do
    {
      v9 = v4;
      sub_62008F70(&v11);
      sub_62008B00((_DWORD *)this, &v12, v9);
      v4 = v11;
    }
    while ( v11 != v2 );
  }
  sub_6200DC70(*(LPVOID *)(this + 4));
  *(_DWORD *)(this + 4) = 0;
  *(_DWORD *)(this + 12) = 0;
  v10 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&v11);
  if ( !--dword_62030624 )
  {
    v10 = (void *)dword_62030620;
    dword_62030620 = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&v11);
  if ( v10 )
    sub_6200DC70(v10);
}

/* ===== sub_6200A3A0 ===== */
/* 6200A3A0..6200A3C8  40 B */
_BYTE *__thiscall sub_6200A3A0(_BYTE *this, char *a2, char a3, _BYTE *a4)
{
  char v5; // al

  *this = *a4;
  v5 = *a2;
  this[8] = a3;
  this[1] = v5;
  sub_6200A3D0(this);
  return this;
}

/* ===== sub_6200A3D0 ===== */
/* 6200A3D0..6200A461  145 B */
_DWORD *__thiscall sub_6200A3D0(_DWORD *this)
{
  _DWORD *v2; // esi
  void *v3; // ebx
  int v4; // esi
  _DWORD *result; // eax
  _BYTE v6[4]; // [esp+10h] [ebp-4h] BYREF

  v2 = (_DWORD *)sub_6200DBE0(0x18u);
  v2[1] = 0;
  v2[5] = 1;
  v3 = v2;
  std::_Lockit::_Lockit((std::_Lockit *)v6);
  if ( !dword_62030620 )
  {
    dword_62030620 = (int)v2;
    *v2 = 0;
    v3 = 0;
    *(_DWORD *)(dword_62030620 + 8) = 0;
  }
  ++dword_62030624;
  std::_Lockit::~_Lockit((std::_Lockit *)v6);
  if ( v3 )
    sub_6200DC70(v3);
  v4 = dword_62030620;
  result = (_DWORD *)sub_6200DBE0(0x18u);
  result[1] = v4;
  result[5] = 0;
  this[1] = result;
  this[3] = 0;
  *result = result;
  *(_DWORD *)(this[1] + 8) = this[1];
  return result;
}

/* ===== unknown_libname_1 ===== */
/* 6200A470..6200A49C  44 B */
// Microsoft VisualC 2-14/net runtime
int unknown_libname_1()
{
  if ( (byte_62030B08 & 1) == 0 )
    byte_62030B08 |= 1u;
  return atexit(nullsub_5);
}

/* ===== nullsub_5 ===== */
/* 6200A4A0..6200A4A1  1 B */
void __cdecl nullsub_5()
{
  ;
}

/* ===== ?Open@CLog@@AAEJPBD@Z ===== */
/* 6200A4B0..6200A524  116 B */
int __thiscall CLog::Open(CLog *this, const char *lpString2)
{
  HANDLE FileA; // eax
  CHAR String1[260]; // [esp+0h] [ebp-104h] BYREF

  sub_6200A530(0, String1, 0x104u);
  lstrcatA(String1, lpString2);
  FileA = CreateFileA(String1, 0x40000000u, 1u, 0, 4u, 0x8000080u, 0);
  CLog::ms_hFile = FileA;
  if ( FileA == (HANDLE)-1 )
    return 1092681985;
  SetEndOfFile(FileA);
  return 0;
}

/* ===== sub_6200A530 ===== */
/* 6200A530..6200A573  67 B */
DWORD __cdecl sub_6200A530(HMODULE hModule, LPSTR lpFilename, DWORD nSize)
{
  DWORD result; // eax
  CHAR v4; // cl
  LPSTR v5; // eax

  result = GetModuleFileNameA(hModule, lpFilename, nSize);
  if ( result )
  {
    v4 = lpFilename[result];
    v5 = &lpFilename[result];
    if ( v4 != 92 )
    {
      do
        v5 = CharPrevExA(0, lpFilename, v5, 0);
      while ( *v5 != 92 );
    }
    v5[1] = 0;
    return v5 - lpFilename;
  }
  return result;
}

/* ===== ?Close@CLog@@AAEJXZ ===== */
/* 6200A580..6200A59E  30 B */
int __thiscall CLog::Close(CLog *this)
{
  if ( CLog::ms_hFile != (HANDLE)-1 )
  {
    CloseHandle(CLog::ms_hFile);
    CLog::ms_hFile = (HANDLE)-1;
  }
  return 0;
}

/* ===== ??0CLog@@QAE@XZ ===== */
/* 6200A5A0..6200A5C1  33 B */
CLog *__thiscall CLog::CLog(CLog *this)
{
  if ( !InterlockedIncrement(&CLog::ms_ref) )
    InterlockedIncrement(&CLog::ms_ref);
  return this;
}

/* ===== ??1CLog@@QAE@XZ ===== */
/* 6200A5D0..6200A5F6  38 B */
void __thiscall CLog::~CLog(CLog *this)
{
  if ( !InterlockedDecrement(&CLog::ms_ref) )
  {
    InterlockedDecrement(&CLog::ms_ref);
    CLog::Close(this);
  }
}

/* ===== ?SetLogFileName@CLog@@QAEJPBD@Z ===== */
/* 6200A600..6200A61E  30 B */
int __thiscall CLog::SetLogFileName(CLog *this, char *a2)
{
  if ( CLog::ms_hFile == (HANDLE)-1 )
    return CLog::Open(this, a2);
  else
    return -249495039;
}

/* ===== ?Logging@CLog@@QAEJPBD@Z ===== */
/* 6200A620..6200A676  86 B */
int __thiscall CLog::Logging(CLog *this, LPCSTR lpString)
{
  int result; // eax
  LPCSTR v4; // esi
  DWORD v5; // eax

  if ( CLog::ms_hFile == (HANDLE)-1 )
  {
    while ( 1 )
    {
      result = CLog::Open(this, aAppstateLog);
      if ( result )
        break;
      if ( CLog::ms_hFile != (HANDLE)-1 )
        goto LABEL_4;
    }
  }
  else
  {
LABEL_4:
    v4 = lpString;
    v5 = lstrlenA(lpString);
    lpString = 0;
    WriteFile(CLog::ms_hFile, v4, v5, (LPDWORD)&lpString, 0);
    return 0;
  }
  return result;
}

/* ===== ?Flush@CLog@@SAXXZ ===== */
/* 6200A680..6200A692  18 B */
void __cdecl CLog::Flush()
{
  if ( CLog::ms_hFile != (HANDLE)-1 )
    FlushFileBuffers(CLog::ms_hFile);
}

/* ===== sub_6200A6A0 ===== */
/* 6200A6A0..6200A6A5  5 B */
// attributes: thunk
int sub_6200A6A0()
{
  return sub_6200A6B0();
}

/* ===== sub_6200A6B0 ===== */
/* 6200A6B0..6200A7AD  253 B */
_BYTE *sub_6200A6B0()
{
  _BYTE *result; // eax
  int v1; // esi
  _DWORD *v2; // edi
  void *v3; // ebp
  int v4; // edi
  _DWORD *v5; // eax
  char v6; // [esp+Bh] [ebp-15h]
  _BYTE v7[4]; // [esp+Ch] [ebp-14h] BYREF
  _BYTE *v8; // [esp+10h] [ebp-10h]
  int v9; // [esp+1Ch] [ebp-4h]

  result = (_BYTE *)sub_6200DBE0(0x10u);
  v1 = (int)result;
  v8 = result;
  v9 = 0;
  if ( result )
  {
    *result = v6;
    result[1] = v6;
    result[8] = 0;
    v2 = (_DWORD *)sub_6200DBE0(0x18u);
    v3 = v2;
    v2[1] = 0;
    v2[5] = 1;
    std::_Lockit::_Lockit((std::_Lockit *)v7);
    if ( !dword_62030660 )
    {
      dword_62030660 = (int)v2;
      *v2 = 0;
      v3 = 0;
      *(_DWORD *)(dword_62030660 + 8) = 0;
    }
    ++dword_6203065C;
    std::_Lockit::~_Lockit((std::_Lockit *)v7);
    if ( v3 )
      sub_6200DC70(v3);
    v4 = dword_62030660;
    v5 = (_DWORD *)sub_6200DBE0(0x18u);
    v5[1] = v4;
    v5[5] = 0;
    *(_DWORD *)(v1 + 4) = v5;
    *(_DWORD *)(v1 + 12) = 0;
    *v5 = v5;
    result = *(_BYTE **)(v1 + 4);
    *((_DWORD *)result + 2) = result;
    CMem::ms_pMan = v1;
  }
  else
  {
    CMem::ms_pMan = 0;
  }
  return result;
}

/* ===== sub_6200A7B0 ===== */
/* 6200A7B0..6200A7BA  10 B */
int sub_6200A7B0()
{
  sub_6200A7C0();
  return atexit(sub_6200A7E0);
}

/* ===== sub_6200A7C0 ===== */
/* 6200A7C0..6200A7CC  12 B */
void sub_6200A7C0()
{
  InitializeCriticalSection(&CMem::ms_cs);
}

/* ===== sub_6200A7E0 ===== */
/* 6200A7E0..6200A800  32 B */
void __cdecl sub_6200A7E0()
{
  if ( (byte_62030654 & 1) == 0 )
  {
    byte_62030654 |= 1u;
    DeleteCriticalSection(&CMem::ms_cs);
  }
}

/* ===== ??0CMem@@QAE@XZ ===== */
/* 6200A800..6200A83E  62 B */
CMem *__thiscall CMem::CMem(CMem *this)
{
  *((_DWORD *)this + 1) = 0;
  *((_DWORD *)this + 2) = 0;
  *((_DWORD *)this + 3) = 0;
  *((_DWORD *)this + 4) = 0;
  *(_DWORD *)this = &CMem::`vftable';
  EnterCriticalSection(&CMem::ms_cs);
  ++CMem::ms_ref;
  LeaveCriticalSection(&CMem::ms_cs);
  return this;
}

/* ===== sub_6200A860 ===== */
/* 6200A860..6200A8B4  84 B */
CMem *__thiscall sub_6200A860(CMem *this, char a2)
{
  if ( (a2 & 2) != 0 )
  {
    `eh vector destructor iterator'(this, 0x14u, *((_DWORD *)this - 1), (void (__thiscall *)(void *))CMem::~CMem);
    if ( (a2 & 1) != 0 )
      sub_6200DC70((char *)this - 4);
    return (CMem *)((char *)this - 4);
  }
  else
  {
    CMem::~CMem(this);
    if ( (a2 & 1) != 0 )
      sub_6200DC70(this);
    return this;
  }
}

/* ===== ??0CMem@@QAE@ABV0@@Z ===== */
/* 6200A8C0..6200A974  180 B */
CMem *__thiscall CMem::CMem(CMem *this, const struct CMem *a2)
{
  _DWORD v4[2]; // [esp+4h] [ebp-1Ch] BYREF
  _DWORD v5[5]; // [esp+Ch] [ebp-14h] BYREF

  *((_DWORD *)this + 1) = 0;
  *((_DWORD *)this + 2) = *((_DWORD *)a2 + 2);
  *((_DWORD *)this + 3) = *((_DWORD *)a2 + 3);
  *((_DWORD *)this + 4) = *((_DWORD *)a2 + 4);
  *(_DWORD *)this = &CMem::`vftable';
  EnterCriticalSection(&CMem::ms_cs);
  v5[4] = 0;
  ++CMem::ms_ref;
  if ( *((_DWORD *)this + 3) )
  {
    v4[0] = *((_DWORD *)this + 3);
    v4[1] = 0;
    sub_6200B090(v5, v4);
    ++*(_DWORD *)(v5[0] + 16);
  }
  LeaveCriticalSection(&CMem::ms_cs);
  return this;
}

/* ===== ??4CMem@@QAEAAV0@ABV0@@Z ===== */
/* 6200A980..6200AA2D  173 B */
CMem *__thiscall CMem::operator=(CMem *this, CMem *a2)
{
  int v3; // ecx
  _DWORD v5[2]; // [esp+Ch] [ebp-1Ch] BYREF
  _DWORD v6[5]; // [esp+14h] [ebp-14h] BYREF

  EnterCriticalSection(&CMem::ms_cs);
  v6[4] = 0;
  if ( a2 != this )
  {
    if ( *((_DWORD *)this + 3) )
      CMem::Free(this);
    *((_DWORD *)this + 2) = *((_DWORD *)a2 + 2);
    v3 = *((_DWORD *)a2 + 3);
    *((_DWORD *)this + 3) = v3;
    *((_DWORD *)this + 4) = *((_DWORD *)a2 + 4);
    if ( v3 )
    {
      v5[0] = v3;
      v5[1] = 0;
      sub_6200B090(v6, v5);
      ++*(_DWORD *)(v6[0] + 16);
    }
  }
  LeaveCriticalSection(&CMem::ms_cs);
  return this;
}

/* ===== ??1CMem@@UAE@XZ ===== */
/* 6200AA30..6200AA99  105 B */
void __thiscall CMem::~CMem(CMem *this)
{
  *(_DWORD *)this = &CMem::`vftable';
  EnterCriticalSection(&CMem::ms_cs);
  CMem::Free(this);
  --CMem::ms_ref;
  LeaveCriticalSection(&CMem::ms_cs);
}

/* ===== ?Alloc@CMem@@QAEPAXI@Z ===== */
/* 6200AAA0..6200AB99  249 B */
int __thiscall CMem::Alloc(CMem *this, size_t Size)
{
  int v3; // eax
  int v5; // eax
  int v6; // esi
  _DWORD v7[2]; // [esp+Ch] [ebp-1Ch] BYREF
  _DWORD v8[5]; // [esp+14h] [ebp-14h] BYREF

  EnterCriticalSection(&CMem::ms_cs);
  v3 = *((_DWORD *)this + 3);
  v8[4] = 0;
  *((_DWORD *)this + 1) = 0;
  if ( v3 )
    CMem::Free(this);
  if ( Size )
  {
    *((_DWORD *)this + 4) = Size;
    *((_DWORD *)this + 2) = 0;
    v5 = sub_6200DBE0(Size);
    *((_DWORD *)this + 3) = v5;
    if ( v5 )
    {
      v7[0] = v5;
      v7[1] = 0;
      sub_6200B090(v8, v7);
      *(_DWORD *)(v8[0] + 16) = 1;
      v6 = *((_DWORD *)this + 3);
      LeaveCriticalSection(&CMem::ms_cs);
      return v6;
    }
    else
    {
      *((_DWORD *)this + 1) = 823329025;
      *((_DWORD *)this + 4) = 0;
      LeaveCriticalSection(&CMem::ms_cs);
      return 0;
    }
  }
  else
  {
    LeaveCriticalSection(&CMem::ms_cs);
    return 0;
  }
}

/* ===== ?Free@CMem@@QAEXXZ ===== */
/* 6200ABA0..6200AC84  228 B */
void __thiscall CMem::Free(CMem *this)
{
  int v2; // eax
  LPVOID *v3; // esi
  int v4; // edi
  int v5; // eax
  int v6; // edi
  int *v7; // eax
  int v8; // eax
  int v9; // ecx
  int v10; // eax
  int v11; // [esp+8h] [ebp-18h] BYREF
  _DWORD v12[5]; // [esp+Ch] [ebp-14h] BYREF

  v12[1] = &CMem::ms_cs;
  EnterCriticalSection(&CMem::ms_cs);
  v2 = *((_DWORD *)this + 3);
  v3 = (LPVOID *)((char *)this + 12);
  v12[4] = 0;
  if ( v2 )
  {
    v4 = CMem::ms_pMan;
    v5 = sub_6200B600((char *)this + 12);
    v6 = *(_DWORD *)(v4 + 4);
    v11 = v5;
    if ( v5 == v6 || (unsigned int)*v3 < *(_DWORD *)(v5 + 12) )
    {
      v12[0] = v6;
      v7 = v12;
    }
    else
    {
      v7 = &v11;
    }
    v8 = *v7;
    v9 = *(_DWORD *)(v8 + 16) - 1;
    *(_DWORD *)(v8 + 16) = v9;
    if ( !v9 )
    {
      sub_6200AC90(v12, v8);
      v10 = *((_DWORD *)this + 2);
      if ( v10 )
      {
        if ( v10 == 3 )
          sub_62017455(*v3);
      }
      else
      {
        sub_6200DC70(*v3);
      }
    }
    *v3 = 0;
    *((_DWORD *)this + 2) = 0;
    *((_DWORD *)this + 4) = 0;
  }
  LeaveCriticalSection(&CMem::ms_cs);
}

/* ===== sub_6200AC90 ===== */
/* 6200AC90..6200B08D  1021 B */
_DWORD *__thiscall sub_6200AC90(_DWORD *this, _DWORD *a2, _DWORD *a3)
{
  _DWORD *v3; // edi
  _DWORD *v4; // esi
  _DWORD *v5; // ebx
  _DWORD *v6; // ebp
  _DWORD *v7; // eax
  _DWORD *i; // ecx
  _DWORD *v9; // edx
  _DWORD *v10; // ebp
  int v11; // eax
  _DWORD *v12; // eax
  int v13; // eax
  _DWORD *v14; // ecx
  int v15; // eax
  _DWORD *v16; // eax
  _DWORD *v17; // eax
  _DWORD *v18; // ecx
  _DWORD *v19; // eax
  int v20; // ebp
  _DWORD *j; // ecx
  _DWORD *v22; // eax
  int v23; // ecx
  _DWORD *v24; // eax
  int v25; // eax
  _DWORD *v26; // ecx
  int v27; // edx
  _DWORD *v28; // edx
  _DWORD *v29; // eax
  int v30; // ecx
  int v31; // edx
  int v32; // edx
  _DWORD *v33; // edx
  int v34; // ecx
  int v35; // edx
  int v36; // edx
  _DWORD *v37; // edx
  _DWORD *v38; // eax
  _DWORD *v39; // ecx
  int v40; // edx
  _DWORD *v41; // edx
  _DWORD *v42; // ecx
  int v43; // edx
  _DWORD *v44; // edx
  int v45; // edx
  int v46; // edx
  _DWORD *v47; // edx
  _DWORD *v48; // ecx
  _DWORD *result; // eax
  _DWORD *v51; // [esp+14h] [ebp-Ch]
  _DWORD *v52; // [esp+18h] [ebp-8h]
  char v53[4]; // [esp+1Ch] [ebp-4h] BYREF

  v3 = a3;
  sub_6200B6B0(&a3);
  v4 = (_DWORD *)*v3;
  v5 = v3 + 2;
  v51 = v3;
  v6 = v3 + 2;
  if ( *v3 == dword_62030660 )
  {
    v4 = (_DWORD *)*v5;
  }
  else
  {
    v7 = (_DWORD *)*v5;
    if ( *v5 != dword_62030660 )
    {
      for ( i = (_DWORD *)*v7; i != (_DWORD *)dword_62030660; i = (_DWORD *)*i )
        v7 = i;
      v4 = (_DWORD *)v7[2];
      v6 = v7 + 2;
      v51 = v7;
    }
  }
  std::_Lockit::_Lockit((std::_Lockit *)v53);
  v9 = v51;
  if ( v51 == v3 )
  {
    v14 = this;
    v4[1] = v51[1];
    v15 = this[1];
    if ( *(_DWORD **)(v15 + 4) == v3 )
    {
      *(_DWORD *)(v15 + 4) = v4;
    }
    else
    {
      v16 = (_DWORD *)v3[1];
      if ( (_DWORD *)*v16 == v3 )
        *v16 = v4;
      else
        v16[2] = v4;
    }
    v17 = (_DWORD *)this[1];
    v52 = v17;
    if ( (_DWORD *)*v17 == v3 )
    {
      if ( *v5 == dword_62030660 )
      {
        *v17 = v3[1];
      }
      else
      {
        v18 = v4;
        if ( *v4 != dword_62030660 )
        {
          v19 = (_DWORD *)*v4;
          do
          {
            v18 = v19;
            v19 = (_DWORD *)*v19;
          }
          while ( v19 != (_DWORD *)dword_62030660 );
          v17 = v52;
        }
        *v17 = v18;
        v14 = this;
      }
    }
    v20 = v14[1];
    if ( *(_DWORD **)(v20 + 8) == v3 )
    {
      if ( *v3 == dword_62030660 )
      {
        j = (_DWORD *)v3[1];
      }
      else
      {
        v22 = (_DWORD *)v4[2];
        for ( j = v4; v22 != (_DWORD *)dword_62030660; v22 = (_DWORD *)v22[2] )
          j = v22;
      }
      *(_DWORD *)(v20 + 8) = j;
    }
    v10 = this;
  }
  else
  {
    *(_DWORD *)(*v3 + 4) = v51;
    *v51 = *v3;
    if ( v51 == (_DWORD *)*v5 )
    {
      v4[1] = v51;
    }
    else
    {
      v4[1] = v51[1];
      *(_DWORD *)v51[1] = v4;
      *v6 = *v5;
      *(_DWORD *)(*v5 + 4) = v51;
    }
    v10 = this;
    v11 = this[1];
    if ( *(_DWORD **)(v11 + 4) == v3 )
    {
      *(_DWORD *)(v11 + 4) = v51;
    }
    else
    {
      v12 = (_DWORD *)v3[1];
      if ( (_DWORD *)*v12 == v3 )
        *v12 = v51;
      else
        v12[2] = v51;
    }
    v51 = v3;
    v9[1] = v3[1];
    v13 = v9[5];
    v9[5] = v3[5];
    v3[5] = v13;
    v9 = v3;
  }
  if ( v9[5] == 1 )
  {
    for ( ; v4 != *(_DWORD **)(v10[1] + 4); v4 = (_DWORD *)v4[1] )
    {
      if ( v4[5] != 1 )
        break;
      v23 = v4[1];
      v24 = *(_DWORD **)v23;
      if ( v4 == *(_DWORD **)v23 )
      {
        v24 = *(_DWORD **)(v23 + 8);
        if ( !v24[5] )
        {
          v24[5] = 1;
          *(_DWORD *)(v4[1] + 20) = 0;
          v25 = v4[1];
          v26 = *(_DWORD **)(v25 + 8);
          *(_DWORD *)(v25 + 8) = *v26;
          if ( *v26 != dword_62030660 )
            *(_DWORD *)(*v26 + 4) = v25;
          v26[1] = *(_DWORD *)(v25 + 4);
          v27 = v10[1];
          if ( v25 == *(_DWORD *)(v27 + 4) )
          {
            *(_DWORD *)(v27 + 4) = v26;
          }
          else
          {
            v28 = *(_DWORD **)(v25 + 4);
            if ( v25 == *v28 )
              *v28 = v26;
            else
              v28[2] = v26;
          }
          *v26 = v25;
          *(_DWORD *)(v25 + 4) = v26;
          v24 = *(_DWORD **)(v4[1] + 8);
        }
        if ( *(_DWORD *)(*v24 + 20) != 1 || *(_DWORD *)(v24[2] + 20) != 1 )
        {
          if ( *(_DWORD *)(v24[2] + 20) == 1 )
          {
            *(_DWORD *)(*v24 + 20) = 1;
            v34 = *v24;
            v24[5] = 0;
            *v24 = *(_DWORD *)(v34 + 8);
            v35 = *(_DWORD *)(v34 + 8);
            if ( v35 != dword_62030660 )
              *(_DWORD *)(v35 + 4) = v24;
            *(_DWORD *)(v34 + 4) = v24[1];
            v36 = v10[1];
            if ( v24 == *(_DWORD **)(v36 + 4) )
            {
              *(_DWORD *)(v36 + 4) = v34;
            }
            else
            {
              v37 = (_DWORD *)v24[1];
              if ( v24 == (_DWORD *)v37[2] )
                v37[2] = v34;
              else
                *v37 = v34;
            }
            *(_DWORD *)(v34 + 8) = v24;
            v24[1] = v34;
            v24 = *(_DWORD **)(v4[1] + 8);
          }
          v24[5] = *(_DWORD *)(v4[1] + 20);
          *(_DWORD *)(v4[1] + 20) = 1;
          *(_DWORD *)(v24[2] + 20) = 1;
          v38 = (_DWORD *)v4[1];
          v39 = (_DWORD *)v38[2];
          v38[2] = *v39;
          if ( *v39 != dword_62030660 )
            *(_DWORD *)(*v39 + 4) = v38;
          v39[1] = v38[1];
          v40 = v10[1];
          if ( v38 == *(_DWORD **)(v40 + 4) )
          {
            *(_DWORD *)(v40 + 4) = v39;
            *v39 = v38;
          }
          else
          {
            v41 = (_DWORD *)v38[1];
            if ( v38 == (_DWORD *)*v41 )
              *v41 = v39;
            else
              v41[2] = v39;
            *v39 = v38;
          }
LABEL_100:
          v38[1] = v39;
          break;
        }
      }
      else
      {
        if ( !v24[5] )
        {
          v24[5] = 1;
          *(_DWORD *)(v4[1] + 20) = 0;
          v29 = (_DWORD *)v4[1];
          v30 = *v29;
          *v29 = *(_DWORD *)(*v29 + 8);
          v31 = *(_DWORD *)(v30 + 8);
          if ( v31 != dword_62030660 )
            *(_DWORD *)(v31 + 4) = v29;
          *(_DWORD *)(v30 + 4) = v29[1];
          v32 = v10[1];
          if ( v29 == *(_DWORD **)(v32 + 4) )
          {
            *(_DWORD *)(v32 + 4) = v30;
          }
          else
          {
            v33 = (_DWORD *)v29[1];
            if ( v29 == (_DWORD *)v33[2] )
              v33[2] = v30;
            else
              *v33 = v30;
          }
          *(_DWORD *)(v30 + 8) = v29;
          v29[1] = v30;
          v24 = *(_DWORD **)v4[1];
        }
        if ( *(_DWORD *)(v24[2] + 20) != 1 || *(_DWORD *)(*v24 + 20) != 1 )
        {
          if ( *(_DWORD *)(*v24 + 20) == 1 )
          {
            *(_DWORD *)(v24[2] + 20) = 1;
            v42 = (_DWORD *)v24[2];
            v24[5] = 0;
            v24[2] = *v42;
            if ( *v42 != dword_62030660 )
              *(_DWORD *)(*v42 + 4) = v24;
            v42[1] = v24[1];
            v43 = v10[1];
            if ( v24 == *(_DWORD **)(v43 + 4) )
            {
              *(_DWORD *)(v43 + 4) = v42;
            }
            else
            {
              v44 = (_DWORD *)v24[1];
              if ( v24 == (_DWORD *)*v44 )
                *v44 = v42;
              else
                v44[2] = v42;
            }
            *v42 = v24;
            v24[1] = v42;
            v24 = *(_DWORD **)v4[1];
          }
          v24[5] = *(_DWORD *)(v4[1] + 20);
          *(_DWORD *)(v4[1] + 20) = 1;
          *(_DWORD *)(*v24 + 20) = 1;
          v38 = (_DWORD *)v4[1];
          v39 = (_DWORD *)*v38;
          *v38 = *(_DWORD *)(*v38 + 8);
          v45 = v39[2];
          if ( v45 != dword_62030660 )
            *(_DWORD *)(v45 + 4) = v38;
          v39[1] = v38[1];
          v46 = v10[1];
          if ( v38 == *(_DWORD **)(v46 + 4) )
          {
            *(_DWORD *)(v46 + 4) = v39;
          }
          else
          {
            v47 = (_DWORD *)v38[1];
            if ( v38 == (_DWORD *)v47[2] )
              v47[2] = v39;
            else
              *v47 = v39;
          }
          v39[2] = v38;
          goto LABEL_100;
        }
      }
      v24[5] = 0;
    }
    v4[5] = 1;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)v53);
  sub_6200DC70(v51);
  v48 = a3;
  --v10[3];
  result = a2;
  *a2 = v48;
  return result;
}

/* ===== sub_6200B090 ===== */
/* 6200B090..6200B2CE  574 B */
int __thiscall sub_6200B090(int this, int a2, _DWORD *a3)
{
  _DWORD *v4; // ebx
  bool v5; // al
  _DWORD *v6; // ecx
  _DWORD *v7; // esi
  _DWORD *v8; // ebp
  _DWORD *v9; // eax
  _DWORD *v10; // eax
  _DWORD *v11; // ebp
  int v12; // eax
  _DWORD *v13; // ecx
  _DWORD *v14; // eax
  _DWORD *v15; // esi
  _DWORD *v16; // eax
  _DWORD *v17; // edx
  _DWORD *v18; // ecx
  int v19; // ecx
  int result; // eax
  _DWORD *v21; // edx
  int v22; // edx
  int v23; // edx
  _DWORD *v24; // [esp+10h] [ebp-4h] BYREF

  v4 = a3;
  v5 = 1;
  v6 = *(_DWORD **)(this + 4);
  v7 = v6;
  v8 = (_DWORD *)v6[1];
  while ( v8 != (_DWORD *)dword_62030660 )
  {
    v7 = v8;
    v5 = *a3 < v8[3];
    if ( *a3 >= v8[3] )
      v8 = (_DWORD *)v8[2];
    else
      v8 = (_DWORD *)*v8;
  }
  if ( *(_BYTE *)(this + 8) )
  {
    v9 = (_DWORD *)sub_6200B630(v7, 0);
    a3 = v9;
    *v9 = dword_62030660;
    v9[2] = dword_62030660;
    sub_6200B700(v9 + 3, v4);
    v10 = *(_DWORD **)(this + 4);
    ++*(_DWORD *)(this + 12);
    if ( v7 == v10 || v8 != (_DWORD *)dword_62030660 || *v4 < v7[3] )
    {
      v13 = a3;
      *v7 = a3;
      v14 = *(_DWORD **)(this + 4);
      if ( v7 == v14 )
      {
        v14[1] = v13;
        *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = v13;
      }
      else if ( v7 == (_DWORD *)*v14 )
      {
        *v14 = a3;
      }
      v11 = a3;
    }
    else
    {
      v11 = a3;
      v7[2] = a3;
      v12 = *(_DWORD *)(this + 4);
      if ( v7 == *(_DWORD **)(v12 + 8) )
        *(_DWORD *)(v12 + 8) = v11;
    }
    v15 = v11;
    while ( v15 != *(_DWORD **)(*(_DWORD *)(this + 4) + 4) )
    {
      v16 = (_DWORD *)v15[1];
      if ( v16[5] )
        break;
      v17 = (_DWORD *)v16[1];
      v18 = (_DWORD *)*v17;
      if ( v16 == (_DWORD *)*v17 )
      {
        v19 = v17[2];
        if ( *(_DWORD *)(v19 + 20) )
        {
          if ( v15 == (_DWORD *)v16[2] )
          {
            v15 = (_DWORD *)v15[1];
            sub_6200B2D0(v16);
          }
          *(_DWORD *)(v15[1] + 20) = 1;
          *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 20) = 0;
          sub_6200B330(*(_DWORD *)(v15[1] + 4));
        }
        else
        {
          v16[5] = 1;
          *(_DWORD *)(v19 + 20) = 1;
          *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 20) = 0;
          v15 = *(_DWORD **)(v15[1] + 4);
        }
      }
      else if ( v18[5] )
      {
        if ( v15 == (_DWORD *)*v16 )
        {
          v15 = (_DWORD *)v15[1];
          sub_6200B330(v16);
        }
        *(_DWORD *)(v15[1] + 20) = 1;
        *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 20) = 0;
        sub_6200B2D0(*(_DWORD *)(v15[1] + 4));
      }
      else
      {
        v16[5] = 1;
        v18[5] = 1;
        *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 20) = 0;
        v15 = *(_DWORD **)(v15[1] + 4);
      }
    }
    *(_DWORD *)(*(_DWORD *)(*(_DWORD *)(this + 4) + 4) + 20) = 1;
    result = a2;
    *(_DWORD *)a2 = v11;
    *(_BYTE *)(a2 + 4) = 1;
  }
  else
  {
    v21 = v7;
    v24 = v7;
    if ( v5 )
    {
      if ( v7 == (_DWORD *)*v6 )
      {
        v22 = *(_DWORD *)sub_6200B390(&a3, v8, v7, a3);
        result = a2;
        *(_DWORD *)a2 = v22;
        *(_BYTE *)(a2 + 4) = 1;
        return result;
      }
      sub_6200B650(&v24);
      v21 = v24;
    }
    if ( v21[3] >= *v4 )
    {
      result = a2;
      *(_DWORD *)a2 = v21;
      *(_BYTE *)(a2 + 4) = 0;
    }
    else
    {
      v23 = *(_DWORD *)sub_6200B390(&a3, v8, v7, v4);
      result = a2;
      *(_DWORD *)a2 = v23;
      *(_BYTE *)(a2 + 4) = 1;
    }
  }
  return result;
}

/* ===== sub_6200B2D0 ===== */
/* 6200B2D0..6200B322  82 B */
_DWORD *__thiscall sub_6200B2D0(_DWORD *this, int a2)
{
  _DWORD *result; // eax
  int v3; // ecx
  _DWORD *v4; // ecx

  result = *(_DWORD **)(a2 + 8);
  *(_DWORD *)(a2 + 8) = *result;
  if ( *result != dword_62030660 )
    *(_DWORD *)(*result + 4) = a2;
  result[1] = *(_DWORD *)(a2 + 4);
  v3 = this[1];
  if ( a2 == *(_DWORD *)(v3 + 4) )
  {
    *(_DWORD *)(v3 + 4) = result;
    *result = a2;
    *(_DWORD *)(a2 + 4) = result;
  }
  else
  {
    v4 = *(_DWORD **)(a2 + 4);
    if ( a2 == *v4 )
      *v4 = result;
    else
      v4[2] = result;
    *result = a2;
    *(_DWORD *)(a2 + 4) = result;
  }
  return result;
}

/* ===== sub_6200B330 ===== */
/* 6200B330..6200B386  86 B */
int __thiscall sub_6200B330(_DWORD *this, _DWORD *a2)
{
  int result; // eax
  int v3; // esi
  int v4; // ecx
  _DWORD *v5; // ecx

  result = *a2;
  *a2 = *(_DWORD *)(*a2 + 8);
  v3 = *(_DWORD *)(result + 8);
  if ( v3 != dword_62030660 )
    *(_DWORD *)(v3 + 4) = a2;
  *(_DWORD *)(result + 4) = a2[1];
  v4 = this[1];
  if ( a2 == *(_DWORD **)(v4 + 4) )
  {
    *(_DWORD *)(v4 + 4) = result;
    *(_DWORD *)(result + 8) = a2;
    a2[1] = result;
  }
  else
  {
    v5 = (_DWORD *)a2[1];
    if ( a2 == (_DWORD *)v5[2] )
      v5[2] = result;
    else
      *v5 = result;
    *(_DWORD *)(result + 8) = a2;
    a2[1] = result;
  }
  return result;
}

/* ===== sub_6200B390 ===== */
/* 6200B390..6200B5F5  613 B */
_DWORD *__thiscall sub_6200B390(_DWORD *this, _DWORD *a2, int a3, _DWORD *a4, _DWORD *a5)
{
  _DWORD *v6; // ebp
  _DWORD *v7; // eax
  int v8; // eax
  _DWORD *v9; // eax
  _DWORD *v10; // eax
  _DWORD *v11; // ecx
  _DWORD *v12; // esi
  _DWORD *v13; // edx
  int v14; // edx
  _DWORD *v15; // ecx
  int v16; // edx
  _DWORD *v17; // edx
  _DWORD *v18; // ecx
  _DWORD *v19; // edx
  int v20; // esi
  int v21; // esi
  _DWORD *v22; // esi
  _DWORD *v23; // ecx
  int v24; // edx
  int v25; // edx
  _DWORD *v26; // edx
  int v27; // esi
  _DWORD *v28; // esi
  _DWORD *result; // eax

  v6 = (_DWORD *)sub_6200DBE0(0x18u);
  v6[1] = a4;
  v6[5] = 0;
  *v6 = dword_62030660;
  v6[2] = dword_62030660;
  sub_6200B700(v6 + 3, a5);
  v7 = (_DWORD *)this[1];
  ++this[3];
  if ( a4 == v7 || a3 != dword_62030660 || *a5 < a4[3] )
  {
    *a4 = v6;
    v9 = (_DWORD *)this[1];
    if ( a4 == v9 )
    {
      v9[1] = v6;
      *(_DWORD *)(this[1] + 8) = v6;
    }
    else if ( a4 == (_DWORD *)*v9 )
    {
      *v9 = v6;
    }
  }
  else
  {
    a4[2] = v6;
    v8 = this[1];
    if ( a4 == *(_DWORD **)(v8 + 8) )
      *(_DWORD *)(v8 + 8) = v6;
  }
  v10 = v6;
  while ( v10 != *(_DWORD **)(this[1] + 4) )
  {
    v11 = (_DWORD *)v10[1];
    if ( v11[5] )
      break;
    v12 = (_DWORD *)v11[1];
    v13 = (_DWORD *)*v12;
    if ( v11 == (_DWORD *)*v12 )
    {
      v14 = v12[2];
      if ( *(_DWORD *)(v14 + 20) )
      {
        if ( v10 == (_DWORD *)v11[2] )
        {
          v10 = (_DWORD *)v10[1];
          v15 = (_DWORD *)v11[2];
          v10[2] = *v15;
          if ( *v15 != dword_62030660 )
            *(_DWORD *)(*v15 + 4) = v10;
          v15[1] = v10[1];
          v16 = this[1];
          if ( v10 == *(_DWORD **)(v16 + 4) )
          {
            *(_DWORD *)(v16 + 4) = v15;
          }
          else
          {
            v17 = (_DWORD *)v10[1];
            if ( v10 == (_DWORD *)*v17 )
              *v17 = v15;
            else
              v17[2] = v15;
          }
          *v15 = v10;
          v10[1] = v15;
        }
        *(_DWORD *)(v10[1] + 20) = 1;
        *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 20) = 0;
        v18 = *(_DWORD **)(v10[1] + 4);
        v19 = (_DWORD *)*v18;
        *v18 = *(_DWORD *)(*v18 + 8);
        v20 = v19[2];
        if ( v20 != dword_62030660 )
          *(_DWORD *)(v20 + 4) = v18;
        v19[1] = v18[1];
        v21 = this[1];
        if ( v18 == *(_DWORD **)(v21 + 4) )
        {
          *(_DWORD *)(v21 + 4) = v19;
          v19[2] = v18;
        }
        else
        {
          v22 = (_DWORD *)v18[1];
          if ( v18 == (_DWORD *)v22[2] )
            v22[2] = v19;
          else
            *v22 = v19;
          v19[2] = v18;
        }
LABEL_51:
        v18[1] = v19;
        continue;
      }
      v11[5] = 1;
      *(_DWORD *)(v14 + 20) = 1;
      *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 20) = 0;
      v10 = *(_DWORD **)(v10[1] + 4);
    }
    else
    {
      if ( v13[5] )
      {
        if ( v10 == (_DWORD *)*v11 )
        {
          v10 = (_DWORD *)v10[1];
          v23 = (_DWORD *)*v11;
          *v10 = v23[2];
          v24 = v23[2];
          if ( v24 != dword_62030660 )
            *(_DWORD *)(v24 + 4) = v10;
          v23[1] = v10[1];
          v25 = this[1];
          if ( v10 == *(_DWORD **)(v25 + 4) )
          {
            *(_DWORD *)(v25 + 4) = v23;
          }
          else
          {
            v26 = (_DWORD *)v10[1];
            if ( v10 == (_DWORD *)v26[2] )
              v26[2] = v23;
            else
              *v26 = v23;
          }
          v23[2] = v10;
          v10[1] = v23;
        }
        *(_DWORD *)(v10[1] + 20) = 1;
        *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 20) = 0;
        v18 = *(_DWORD **)(v10[1] + 4);
        v19 = (_DWORD *)v18[2];
        v18[2] = *v19;
        if ( *v19 != dword_62030660 )
          *(_DWORD *)(*v19 + 4) = v18;
        v19[1] = v18[1];
        v27 = this[1];
        if ( v18 == *(_DWORD **)(v27 + 4) )
        {
          *(_DWORD *)(v27 + 4) = v19;
        }
        else
        {
          v28 = (_DWORD *)v18[1];
          if ( v18 == (_DWORD *)*v28 )
            *v28 = v19;
          else
            v28[2] = v19;
        }
        *v19 = v18;
        goto LABEL_51;
      }
      v11[5] = 1;
      v13[5] = 1;
      *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 20) = 0;
      v10 = *(_DWORD **)(v10[1] + 4);
    }
  }
  *(_DWORD *)(*(_DWORD *)(this[1] + 4) + 20) = 1;
  result = a2;
  *a2 = v6;
  return result;
}

/* ===== sub_6200B600 ===== */
/* 6200B600..6200B62D  45 B */
_DWORD *__thiscall sub_6200B600(_DWORD *this, _DWORD *a2)
{
  _DWORD *result; // eax
  _DWORD *v3; // ecx

  result = (_DWORD *)this[1];
  v3 = (_DWORD *)result[1];
  while ( v3 != (_DWORD *)dword_62030660 )
  {
    if ( v3[3] >= *a2 )
    {
      result = v3;
      v3 = (_DWORD *)*v3;
    }
    else
    {
      v3 = (_DWORD *)v3[2];
    }
  }
  return result;
}

/* ===== sub_6200B630 ===== */
/* 6200B630..6200B64B  27 B */
int __stdcall sub_6200B630(int a1, int a2)
{
  int result; // eax

  result = sub_6200DBE0(0x18u);
  *(_DWORD *)(result + 4) = a1;
  *(_DWORD *)(result + 20) = a2;
  return result;
}

/* ===== sub_6200B650 ===== */
/* 6200B650..6200B6A1  81 B */
_DWORD *__thiscall sub_6200B650(void *this)
{
  _DWORD *v1; // eax
  _DWORD *result; // eax
  _DWORD *v3; // edx

  v1 = *(_DWORD **)this;
  if ( *(_DWORD *)(*(_DWORD *)this + 20) || *(_DWORD **)(v1[1] + 4) != v1 )
  {
    v3 = (_DWORD *)*v1;
    if ( *v1 == dword_62030660 )
    {
      for ( result = (_DWORD *)v1[1]; *(_DWORD *)this == *result; result = (_DWORD *)result[1] )
        *(_DWORD *)this = result;
      *(_DWORD *)this = result;
    }
    else
    {
      for ( result = (_DWORD *)v3[2]; result != (_DWORD *)dword_62030660; result = (_DWORD *)result[2] )
        v3 = result;
      *(_DWORD *)this = v3;
    }
  }
  else
  {
    result = (_DWORD *)v1[2];
    *(_DWORD *)this = result;
  }
  return result;
}

/* ===== sub_6200B6B0 ===== */
/* 6200B6B0..6200B6F3  67 B */
_DWORD *__thiscall sub_6200B6B0(void *this)
{
  _DWORD *v1; // edx
  _DWORD *result; // eax

  v1 = *(_DWORD **)(*(_DWORD *)this + 8);
  if ( v1 == (_DWORD *)dword_62030660 )
  {
    for ( result = *(_DWORD **)(*(_DWORD *)this + 4); *(_DWORD *)this == result[2]; result = (_DWORD *)result[1] )
      *(_DWORD *)this = result;
    if ( *(_DWORD **)(*(_DWORD *)this + 8) != result )
      *(_DWORD *)this = result;
  }
  else
  {
    for ( result = (_DWORD *)*v1; result != (_DWORD *)dword_62030660; result = (_DWORD *)*result )
      v1 = result;
    *(_DWORD *)this = v1;
  }
  return result;
}

/* ===== sub_6200B700 ===== */
/* 6200B700..6200B717  23 B */
_DWORD *__cdecl sub_6200B700(_DWORD *a1, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a1;
  if ( a1 )
  {
    *a1 = *a2;
    a1[1] = a2[1];
  }
  return result;
}

/* ===== sub_6200B720 ===== */
/* 6200B720..6200B84E  302 B */
LPCRITICAL_SECTION __thiscall sub_6200B720(LPCRITICAL_SECTION lpCriticalSection)
{
  _DWORD *v2; // ebp
  _DWORD *v3; // eax
  char v5; // [esp+13h] [ebp-19h]
  void *v6; // [esp+14h] [ebp-18h]
  _BYTE v7[4]; // [esp+18h] [ebp-14h] BYREF
  LPCRITICAL_SECTION v8; // [esp+1Ch] [ebp-10h]
  int v9; // [esp+28h] [ebp-4h]

  lpCriticalSection[1].OwningThread = HANDLE_FLAG_INHERIT;
  lpCriticalSection[1].LockSemaphore = HANDLE_FLAG_INHERIT;
  lpCriticalSection[1].DebugInfo = 0;
  lpCriticalSection[1].LockCount = 0;
  lpCriticalSection[1].RecursionCount = 0;
  lpCriticalSection[1].SpinCount = 0;
  lpCriticalSection[2].DebugInfo = 0;
  v8 = lpCriticalSection;
  LOBYTE(lpCriticalSection[2].LockCount) = v5;
  BYTE1(lpCriticalSection[2].LockCount) = v5;
  LOBYTE(lpCriticalSection[2].OwningThread) = 0;
  v2 = (_DWORD *)sub_6200DBE0(0x14u);
  v6 = v2;
  v2[1] = 0;
  v2[4] = 1;
  std::_Lockit::_Lockit((std::_Lockit *)v7);
  if ( !dword_62030668 )
  {
    dword_62030668 = (int)v2;
    *v2 = 0;
    v6 = 0;
    *(_DWORD *)(dword_62030668 + 8) = 0;
  }
  ++dword_62030664;
  std::_Lockit::~_Lockit((std::_Lockit *)v7);
  if ( v6 )
    sub_6200DC70(v6);
  v3 = (_DWORD *)sub_6200D2A0(dword_62030668, 0);
  lpCriticalSection[2].RecursionCount = (LONG)v3;
  lpCriticalSection[2].LockSemaphore = 0;
  *v3 = v3;
  *(_DWORD *)(lpCriticalSection[2].RecursionCount + 8) = lpCriticalSection[2].RecursionCount;
  v9 = 0;
  CTimeCounter::CTimeCounter(&lpCriticalSection[2].SpinCount, 0x7FFFFFFF);
  lpCriticalSection[3].LockCount = 0;
  lpCriticalSection[3].RecursionCount = 0;
  InitializeCriticalSection(lpCriticalSection);
  EnterCriticalSection(lpCriticalSection);
  lpCriticalSection[1].DebugInfo = (PRTL_CRITICAL_SECTION_DEBUG)CreateEventA(0, 0, 0, 0);
  lpCriticalSection[1].LockCount = (LONG)CreateEventA(0, 0, 0, 0);
  LeaveCriticalSection(lpCriticalSection);
  return lpCriticalSection;
}

/* ===== sub_6200B850 ===== */
/* 6200B850..6200B93A  234 B */
void __thiscall sub_6200B850(int this)
{
  _DWORD *v2; // edi
  int v3; // ecx
  _DWORD *v4; // eax
  void *i; // ebx
  int v6; // eax
  _DWORD *v7; // edi
  _DWORD *v8; // eax
  _DWORD *v9; // ebx
  void *v10; // esi
  _DWORD *v11; // [esp+10h] [ebp-Ch] BYREF
  char v12[4]; // [esp+14h] [ebp-8h] BYREF
  char v13[4]; // [esp+18h] [ebp-4h] BYREF

  v2 = *(_DWORD **)(this + 4);
  v3 = *(_DWORD *)(this + 12);
  v4 = (_DWORD *)*v2;
  v11 = (_DWORD *)*v2;
  if ( v3 )
  {
    v6 = dword_62030668;
    v7 = (_DWORD *)v2[1];
    for ( i = v7; v7 != (_DWORD *)dword_62030668; i = v7 )
    {
      sub_6200CE40(v7[2]);
      v7 = (_DWORD *)*v7;
      sub_6200DC70(i);
      v6 = dword_62030668;
    }
    *(_DWORD *)(*(_DWORD *)(this + 4) + 4) = v6;
    v8 = *(_DWORD **)(this + 4);
    *(_DWORD *)(this + 12) = 0;
    *v8 = v8;
    *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = *(_DWORD *)(this + 4);
    sub_6200C730(v12);
  }
  else if ( v4 != v2 )
  {
    do
    {
      v9 = v4;
      sub_6200CD80(&v11);
      sub_6200C980(v13, v9);
      v4 = v11;
    }
    while ( v11 != v2 );
  }
  sub_6200DC70(*(LPVOID *)(this + 4));
  *(_DWORD *)(this + 4) = 0;
  *(_DWORD *)(this + 12) = 0;
  v10 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&v11);
  if ( !--dword_62030664 )
  {
    v10 = (void *)dword_62030668;
    dword_62030668 = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&v11);
  if ( v10 )
    sub_6200DC70(v10);
}

/* ===== sub_6200B940 ===== */
/* 6200B940..6200BAEC  428 B */
void __thiscall sub_6200B940(LPCRITICAL_SECTION lpCriticalSection)
{
  _DWORD *RecursionCount; // ebp
  _DWORD *v3; // eax
  HANDLE *v4; // edi
  _DWORD *v5; // edi
  HANDLE LockSemaphore; // ecx
  LONG *p_LockCount; // esi
  _DWORD *v8; // eax
  _DWORD *v9; // eax
  _DWORD *v10; // ebp
  void *v11; // esi
  _DWORD *i; // [esp+8h] [ebp-1Ch] BYREF
  LPCRITICAL_SECTION v13; // [esp+Ch] [ebp-18h] BYREF
  LPCRITICAL_SECTION v14; // [esp+10h] [ebp-14h] BYREF
  char v15[4]; // [esp+14h] [ebp-10h] BYREF
  int v16; // [esp+20h] [ebp-4h]

  v13 = lpCriticalSection;
  v16 = 1;
  sub_6200BC90(lpCriticalSection);
  if ( lpCriticalSection[2].DebugInfo )
  {
    SetEvent((HANDLE)lpCriticalSection[1].LockCount);
    WaitForSingleObject(lpCriticalSection[2].DebugInfo, 0xBB8u);
    CloseHandle(lpCriticalSection[2].DebugInfo);
  }
  v14 = lpCriticalSection;
  EnterCriticalSection(lpCriticalSection);
  RecursionCount = (_DWORD *)lpCriticalSection[2].RecursionCount;
  LOBYTE(v16) = 2;
  v3 = (_DWORD *)*RecursionCount;
  for ( i = (_DWORD *)*RecursionCount; i != RecursionCount; v3 = i )
  {
    v4 = (HANDLE *)v3[3];
    if ( v4 )
    {
      if ( v4[7] )
        CloseHandle(v4[7]);
      sub_6200DC70(v4);
    }
    sub_6200CD80(&i);
  }
  LeaveCriticalSection(lpCriticalSection);
  if ( lpCriticalSection[1].DebugInfo )
    CloseHandle(lpCriticalSection[1].DebugInfo);
  if ( lpCriticalSection[1].LockCount )
    CloseHandle((HANDLE)lpCriticalSection[1].LockCount);
  DeleteCriticalSection(lpCriticalSection);
  LOBYTE(v16) = 0;
  CTimeCounter::~CTimeCounter((CTimeCounter *)&lpCriticalSection[2].SpinCount);
  v5 = (_DWORD *)lpCriticalSection[2].RecursionCount;
  LockSemaphore = lpCriticalSection[2].LockSemaphore;
  p_LockCount = &lpCriticalSection[2].LockCount;
  v8 = (_DWORD *)*v5;
  v16 = -1;
  i = v8;
  if ( LockSemaphore )
  {
    sub_6200CE40(v5[1]);
    *(_DWORD *)(p_LockCount[1] + 4) = dword_62030668;
    v9 = (_DWORD *)p_LockCount[1];
    p_LockCount[3] = 0;
    *v9 = v9;
    *(_DWORD *)(p_LockCount[1] + 8) = p_LockCount[1];
    sub_6200C730(&v14);
  }
  else if ( v8 != v5 )
  {
    do
    {
      v10 = v8;
      sub_6200CD80(&i);
      sub_6200C980(v15, v10);
      v8 = i;
    }
    while ( i != v5 );
  }
  sub_6200DC70((LPVOID)p_LockCount[1]);
  p_LockCount[1] = 0;
  p_LockCount[3] = 0;
  v11 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&v13);
  if ( !--dword_62030664 )
  {
    v11 = (void *)dword_62030668;
    dword_62030668 = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&v13);
  if ( v11 )
    sub_6200DC70(v11);
}

/* ===== sub_6200BAF0 ===== */
/* 6200BAF0..6200BBA5  181 B */
int __thiscall sub_6200BAF0(LPCRITICAL_SECTION lpCriticalSection)
{
  struct _RTL_CRITICAL_SECTION_DEBUG *v3; // eax

  EnterCriticalSection(lpCriticalSection);
  if ( (lpCriticalSection[3].RecursionCount & 1) != 0
    || (lpCriticalSection[3].LockCount = (__int64)(((double (__thiscall *)(ULONG_PTR))*(_DWORD *)(*(_DWORD *)lpCriticalSection[2].SpinCount
                                                                                                + 20))(lpCriticalSection[2].SpinCount)
                                                 * 1000.0),
        v3 = (struct _RTL_CRITICAL_SECTION_DEBUG *)_beginthreadex(
                                                     0,
                                                     0,
                                                     StartAddress,
                                                     lpCriticalSection,
                                                     0,
                                                     &lpCriticalSection[1].SpinCount),
        (lpCriticalSection[2].DebugInfo = v3) != 0) )
  {
    LeaveCriticalSection(lpCriticalSection);
    return 0;
  }
  else
  {
    LeaveCriticalSection(lpCriticalSection);
    return 1897136385;
  }
}

/* ===== StartAddress ===== */
/* 6200BBB0..6200BBCD  29 B */
int __stdcall StartAddress(struct _RTL_CRITICAL_SECTION *lpCriticalSection)
{
  int result; // eax

  result = sub_6200BBD0(lpCriticalSection);
  if ( !result )
  {
    sub_6200BCC0(lpCriticalSection);
    return 0;
  }
  return result;
}

/* ===== sub_6200BBD0 ===== */
/* 6200BBD0..6200BC87  183 B */
int __thiscall sub_6200BBD0(LPCRITICAL_SECTION lpCriticalSection)
{
  HANDLE LockSemaphore; // eax
  HANDLE OwningThread; // eax
  MMRESULT v5; // eax
  HANDLE v6; // [esp-10h] [ebp-1Ch]
  TIMECALLBACK *DebugInfo; // [esp-Ch] [ebp-18h]
  timecaps_tag ptc; // [esp+4h] [ebp-8h] BYREF

  EnterCriticalSection(lpCriticalSection);
  if ( timeGetDevCaps(&ptc, 8u) )
  {
    LeaveCriticalSection(lpCriticalSection);
    return -2129395200;
  }
  else
  {
    LockSemaphore = lpCriticalSection[1].LockSemaphore;
    if ( (unsigned int)LockSemaphore <= ptc.wPeriodMin )
      LockSemaphore = (HANDLE)ptc.wPeriodMin;
    lpCriticalSection[1].LockSemaphore = LockSemaphore;
    if ( timeBeginPeriod((UINT)LockSemaphore) )
    {
      LeaveCriticalSection(lpCriticalSection);
      return -2129395199;
    }
    else
    {
      OwningThread = lpCriticalSection[1].OwningThread;
      if ( (unsigned int)OwningThread <= ptc.wPeriodMin )
        OwningThread = (HANDLE)ptc.wPeriodMin;
      DebugInfo = (TIMECALLBACK *)lpCriticalSection[1].DebugInfo;
      v6 = lpCriticalSection[1].LockSemaphore;
      lpCriticalSection[1].OwningThread = OwningThread;
      v5 = timeSetEvent((UINT)OwningThread, (UINT)v6, DebugInfo, 0, 0x11u);
      if ( v5 )
      {
        lpCriticalSection[1].RecursionCount = v5;
        lpCriticalSection[3].RecursionCount |= 1u;
        LeaveCriticalSection(lpCriticalSection);
        return 0;
      }
      else
      {
        timeEndPeriod((UINT)lpCriticalSection[1].LockSemaphore);
        LeaveCriticalSection(lpCriticalSection);
        return -2129395198;
      }
    }
  }
}

/* ===== sub_6200BC90 ===== */
/* 6200BC90..6200BCBD  45 B */
void __thiscall sub_6200BC90(LPCRITICAL_SECTION lpCriticalSection)
{
  EnterCriticalSection(lpCriticalSection);
  if ( (lpCriticalSection[3].RecursionCount & 1) != 0 )
  {
    timeKillEvent(lpCriticalSection[1].RecursionCount);
    timeEndPeriod((UINT)lpCriticalSection[1].LockSemaphore);
  }
  LeaveCriticalSection(lpCriticalSection);
}

/* ===== sub_6200BCC0 ===== */
/* 6200BCC0..6200BD04  68 B */
DWORD __thiscall sub_6200BCC0(LPCRITICAL_SECTION lpCriticalSection)
{
  PRTL_CRITICAL_SECTION_DEBUG DebugInfo; // eax
  void *LockCount; // ecx
  DWORD v4; // eax
  DWORD result; // eax
  HANDLE Handles[2]; // [esp+8h] [ebp-8h] BYREF

  DebugInfo = lpCriticalSection[1].DebugInfo;
  LockCount = (void *)lpCriticalSection[1].LockCount;
  Handles[0] = DebugInfo;
  Handles[1] = LockCount;
  do
  {
    while ( 1 )
    {
      v4 = WaitForMultipleObjects(2u, Handles, 0, 0xBB8u);
      if ( v4 )
        break;
      sub_6200BD10(lpCriticalSection);
    }
    result = v4 - 1;
  }
  while ( result );
  return result;
}

/* ===== sub_6200BD10 ===== */
/* 6200BD10..6200BE4D  317 B */
void __thiscall sub_6200BD10(LPCRITICAL_SECTION lpCriticalSection)
{
  ULONG_PTR SpinCount; // ecx
  unsigned int v3; // ebp
  _DWORD *RecursionCount; // eax
  _DWORD *v5; // edi
  int v6; // ecx
  int v7; // esi
  HWND v8; // eax
  HANDLE *v9; // esi
  _DWORD **v10; // eax
  _DWORD *j; // eax
  int i; // eax
  _DWORD v13[5]; // [esp+Ch] [ebp-14h] BYREF

  v13[1] = lpCriticalSection;
  EnterCriticalSection(lpCriticalSection);
  SpinCount = lpCriticalSection[2].SpinCount;
  v13[4] = 0;
  v3 = (__int64)(((double (__thiscall *)(ULONG_PTR))*(_DWORD *)(*(_DWORD *)SpinCount + 20))(SpinCount) * 1000.0);
  lpCriticalSection[3].LockCount = v3;
  RecursionCount = (_DWORD *)lpCriticalSection[2].RecursionCount;
  v5 = (_DWORD *)*RecursionCount;
  if ( (_DWORD *)*RecursionCount != RecursionCount )
  {
    v6 = dword_62030668;
    while ( 1 )
    {
      v7 = v5[3];
      if ( *(_DWORD *)v7 > v3 )
        goto LABEL_16;
      v8 = *(HWND *)(v7 + 12);
      if ( v8 )
      {
        PostMessageA(v8, *(_DWORD *)(v7 + 16), *(_DWORD *)(v7 + 20), *(_DWORD *)(v7 + 24));
      }
      else if ( *(_DWORD *)(v7 + 28) )
      {
        SetEvent(*(HANDLE *)(v7 + 28));
      }
      else
      {
        *(_DWORD *)(v7 + 8) = 1;
      }
      if ( !*(_DWORD *)(v7 + 8) )
        break;
      v9 = (HANDLE *)v5[3];
      if ( v9 )
      {
        if ( v9[7] )
          CloseHandle(v9[7]);
        sub_6200DC70(v9);
      }
      sub_6200C980(v13, v5);
      v5 = (_DWORD *)v13[0];
      v6 = dword_62030668;
LABEL_24:
      if ( v5 == (_DWORD *)lpCriticalSection[2].RecursionCount )
        goto LABEL_25;
    }
    *(_DWORD *)v7 += *(_DWORD *)(v7 + 4);
    v6 = dword_62030668;
LABEL_16:
    v10 = (_DWORD **)v5[2];
    if ( v10 == (_DWORD **)v6 )
    {
      for ( i = v5[1]; v5 == *(_DWORD **)(i + 8); i = *(_DWORD *)(i + 4) )
        v5 = (_DWORD *)i;
      if ( v5[2] != i )
        v5 = (_DWORD *)i;
    }
    else
    {
      v5 = (_DWORD *)v5[2];
      for ( j = *v10; j != (_DWORD *)v6; j = (_DWORD *)*j )
        v5 = j;
    }
    goto LABEL_24;
  }
LABEL_25:
  LeaveCriticalSection(lpCriticalSection);
}

/* ===== sub_6200BE50 ===== */
/* 6200BE50..6200BF7F  303 B */
int __thiscall sub_6200BE50(
        LPCRITICAL_SECTION lpCriticalSection,
        _DWORD *a2,
        int a3,
        int a4,
        int a5,
        int a6,
        int a7,
        int a8)
{
  _DWORD *v9; // ebx
  int v11; // ebp
  _DWORD *v12; // eax
  int v13; // ecx
  _BYTE v14[8]; // [esp+14h] [ebp-14h] BYREF
  int v15; // [esp+24h] [ebp-4h]

  EnterCriticalSection(lpCriticalSection);
  v9 = a2;
  v15 = 0;
  *a2 = 0;
  if ( (lpCriticalSection[3].RecursionCount & 1) != 0 )
  {
    if ( a3 && (v11 = a7) != 0 )
    {
      v12 = (_DWORD *)sub_6200DBE0(0x20u);
      if ( v12 )
      {
        *v12 = 0;
        v12[1] = 0;
        v12[2] = 1;
        v12[3] = 0;
        v12[4] = 0;
        v12[5] = 0;
        v12[6] = 0;
        v12[7] = 0;
      }
      else
      {
        v12 = 0;
      }
      a2 = v12;
      if ( v12 )
      {
        *v12 = v11 + lpCriticalSection[3].LockCount;
        v13 = a8;
        a2[1] = v11;
        a2[2] = v13;
        a2[3] = a3;
        a2[4] = a4;
        a2[5] = a5;
        a2[6] = a6;
        sub_6200C740(v14, &a2);
        *v9 = a2;
        LeaveCriticalSection(lpCriticalSection);
        return 0;
      }
      else
      {
        LeaveCriticalSection(lpCriticalSection);
        return 838860798;
      }
    }
    else
    {
      LeaveCriticalSection(lpCriticalSection);
      return -234881025;
    }
  }
  else
  {
    LeaveCriticalSection(lpCriticalSection);
    return -234881028;
  }
}

/* ===== sub_6200BF80 ===== */
/* 6200BF80..6200C089  265 B */
int __thiscall sub_6200BF80(LPCRITICAL_SECTION lpCriticalSection, _DWORD *a2, int a3, int a4)
{
  _DWORD *v5; // ebp
  int v6; // ebx
  bool v7; // zf
  _DWORD *v9; // eax
  int v10; // edx
  _BYTE v11[8]; // [esp+14h] [ebp-14h] BYREF
  int v12; // [esp+24h] [ebp-4h]

  EnterCriticalSection(lpCriticalSection);
  v5 = a2;
  v6 = a3;
  v7 = a3 == 0;
  v12 = 0;
  *a2 = 0;
  if ( v7 )
  {
    LeaveCriticalSection(lpCriticalSection);
    return -234881025;
  }
  v9 = (_DWORD *)sub_6200DBE0(0x20u);
  if ( v9 )
  {
    *v9 = 0;
    v9[1] = 0;
    v9[2] = 1;
    v9[3] = 0;
    v9[4] = 0;
    v9[5] = 0;
    v9[6] = 0;
    v9[7] = 0;
  }
  else
  {
    v9 = 0;
  }
  a2 = v9;
  if ( v9 )
  {
    a2[7] = CreateEventA(0, 0, 0, 0);
    if ( a2[7] )
    {
      *a2 = v6 + lpCriticalSection[3].LockCount;
      v10 = a4;
      a2[1] = v6;
      a2[2] = v10;
      sub_6200C740(v11, &a2);
      *v5 = a2;
      LeaveCriticalSection(lpCriticalSection);
      return 0;
    }
    if ( a2 )
      sub_6200DC70(a2);
  }
  LeaveCriticalSection(lpCriticalSection);
  return 838860798;
}

/* ===== sub_6200C090 ===== */
/* 6200C090..6200C15F  207 B */
int __thiscall sub_6200C090(LPCRITICAL_SECTION lpCriticalSection, unsigned int a2, unsigned int a3)
{
  unsigned int v4; // ebx
  int *v5; // eax
  int v6; // eax
  int *v7; // eax
  int v8; // edi
  int v9; // ecx
  _DWORD v11[4]; // [esp+Ch] [ebp-10h] BYREF

  v11[0] = lpCriticalSection;
  EnterCriticalSection(lpCriticalSection);
  v4 = a3;
  v11[3] = 0;
  if ( !a3
    || ((a3 = a2, sub_6200CE00(&a2, &a3), a2 == lpCriticalSection[2].RecursionCount) || a3 < *(_DWORD *)(a2 + 12)
      ? (v11[0] = lpCriticalSection[2].RecursionCount, v5 = v11)
      : (v5 = (int *)&a2),
        v6 = *v5,
        v6 == lpCriticalSection[2].RecursionCount) )
  {
    LeaveCriticalSection(lpCriticalSection);
    return -234881025;
  }
  else
  {
    v7 = *(int **)(v6 + 12);
    v8 = v7[1];
    v9 = *v7;
    v7[1] = v4;
    *v7 = v4 - v8 + v9;
    LeaveCriticalSection(lpCriticalSection);
    return 0;
  }
}

/* ===== sub_6200C160 ===== */
/* 6200C160..6200C231  209 B */
int __thiscall sub_6200C160(LPCRITICAL_SECTION lpCriticalSection, unsigned int a2)
{
  int *v3; // eax
  int v4; // ebp
  HANDLE *v5; // ebx
  int v7; // [esp+10h] [ebp-18h] BYREF
  _DWORD v8[5]; // [esp+14h] [ebp-14h] BYREF

  v8[1] = lpCriticalSection;
  EnterCriticalSection(lpCriticalSection);
  v8[4] = 0;
  sub_6200CE00(&v7, &a2);
  if ( v7 == lpCriticalSection[2].RecursionCount || a2 < *(_DWORD *)(v7 + 12) )
  {
    v8[0] = lpCriticalSection[2].RecursionCount;
    v3 = v8;
  }
  else
  {
    v3 = &v7;
  }
  v4 = *v3;
  if ( *v3 == lpCriticalSection[2].RecursionCount )
  {
    LeaveCriticalSection(lpCriticalSection);
    return -234881025;
  }
  else
  {
    v5 = *(HANDLE **)(v4 + 12);
    if ( v5 )
    {
      if ( v5[7] )
        CloseHandle(v5[7]);
      sub_6200DC70(v5);
    }
    sub_6200C980(&a2, v4);
    LeaveCriticalSection(lpCriticalSection);
    return 0;
  }
}

/* ===== sub_6200C240 ===== */
/* 6200C240..6200C304  196 B */
int __thiscall sub_6200C240(LPCRITICAL_SECTION lpCriticalSection, unsigned int a2)
{
  int *v3; // eax
  int v4; // eax
  int v5; // edx
  int v7; // [esp+8h] [ebp-14h] BYREF
  _DWORD v8[4]; // [esp+Ch] [ebp-10h] BYREF

  v8[0] = lpCriticalSection;
  EnterCriticalSection(lpCriticalSection);
  v8[3] = 0;
  sub_6200CE00(&v7, &a2);
  if ( v7 == lpCriticalSection[2].RecursionCount || a2 < *(_DWORD *)(v7 + 12) )
  {
    v8[0] = lpCriticalSection[2].RecursionCount;
    v3 = v8;
  }
  else
  {
    v3 = &v7;
  }
  v4 = *v3;
  if ( v4 == lpCriticalSection[2].RecursionCount || (v5 = *(_DWORD *)(v4 + 12), !*(_DWORD *)(v5 + 28)) )
  {
    LeaveCriticalSection(lpCriticalSection);
    return -234881025;
  }
  else
  {
    SetEvent(*(HANDLE *)(v5 + 28));
    LeaveCriticalSection(lpCriticalSection);
    return 0;
  }
}

/* ===== sub_6200C310 ===== */
/* 6200C310..6200C3DD  205 B */
int __thiscall sub_6200C310(LPCRITICAL_SECTION lpCriticalSection, _DWORD *a2, unsigned int a3)
{
  int *v4; // eax
  int v5; // eax
  int v6; // eax
  int v8; // [esp+8h] [ebp-14h] BYREF
  _DWORD v9[4]; // [esp+Ch] [ebp-10h] BYREF

  v9[0] = lpCriticalSection;
  EnterCriticalSection(lpCriticalSection);
  v9[3] = 0;
  sub_6200CE00(&v8, &a3);
  if ( v8 == lpCriticalSection[2].RecursionCount || a3 < *(_DWORD *)(v8 + 12) )
  {
    v9[0] = lpCriticalSection[2].RecursionCount;
    v4 = v9;
  }
  else
  {
    v4 = &v8;
  }
  v5 = *v4;
  if ( v5 == lpCriticalSection[2].RecursionCount || (v6 = *(_DWORD *)(*(_DWORD *)(v5 + 12) + 28)) == 0 )
  {
    *a2 = 0;
    LeaveCriticalSection(lpCriticalSection);
    return -234881025;
  }
  else
  {
    *a2 = v6;
    LeaveCriticalSection(lpCriticalSection);
    return 0;
  }
}

/* ===== ??0CMMTimer@@QAE@XZ ===== */
/* 6200C3E0..6200C4A3  195 B */
CMMTimer *__thiscall CMMTimer::CMMTimer(CMMTimer *this)
{
  int v2; // ebp
  struct _RTL_CRITICAL_SECTION *v3; // eax
  int v4; // eax

  *(_DWORD *)this = 0;
  *((_DWORD *)this + 1) = 0;
  v2 = sub_6200DBE0(1u);
  if ( v2 )
  {
    if ( !InterlockedIncrement(&dword_6202B2E0) )
    {
      InterlockedIncrement(&dword_6202B2E0);
      v3 = (struct _RTL_CRITICAL_SECTION *)sub_6200DBE0(0x54u);
      if ( v3 )
      {
        dword_6203066C = sub_6200B720(v3);
        v4 = v2;
        goto LABEL_8;
      }
      dword_6203066C = 0;
    }
    v4 = v2;
  }
  else
  {
    v4 = 0;
  }
LABEL_8:
  *((_DWORD *)this + 1) = v4;
  if ( (dword_6203066C[3].RecursionCount & 1) == 0 )
    sub_6200BAF0(dword_6203066C);
  return this;
}

/* ===== ??0CMMTimer@@QAE@ABV0@@Z ===== */
/* 6200C4B0..6200C57D  205 B */
CMMTimer *__thiscall CMMTimer::CMMTimer(CMMTimer *this, const struct CMMTimer *a2)
{
  int v3; // ebx
  struct _RTL_CRITICAL_SECTION *v4; // eax

  *(_DWORD *)this = *(_DWORD *)a2;
  v3 = sub_6200DBE0(1u);
  if ( v3 )
  {
    if ( !InterlockedIncrement(&dword_6202B2E0) )
    {
      InterlockedIncrement(&dword_6202B2E0);
      v4 = (struct _RTL_CRITICAL_SECTION *)sub_6200DBE0(0x54u);
      if ( v4 )
      {
        dword_6203066C = sub_6200B720(v4);
        *((_DWORD *)this + 1) = v3;
        return this;
      }
      dword_6203066C = 0;
    }
    *((_DWORD *)this + 1) = v3;
    return this;
  }
  else
  {
    *((_DWORD *)this + 1) = 0;
    return this;
  }
}

/* ===== ??4CMMTimer@@QAEAAV0@ABV0@@Z ===== */
/* 6200C580..6200C591  17 B */
_DWORD *__thiscall CMMTimer::operator=(_DWORD *this, _DWORD *a2)
{
  _DWORD *result; // eax

  result = this;
  if ( this != a2 )
    *this = *a2;
  return result;
}

/* ===== ??1CMMTimer@@QAE@XZ ===== */
/* 6200C5A0..6200C5F1  81 B */
void __thiscall CMMTimer::~CMMTimer(CMMTimer *this)
{
  void *v1; // edi
  LPCRITICAL_SECTION v2; // esi

  v1 = (void *)*((_DWORD *)this + 1);
  if ( v1 )
  {
    if ( !InterlockedDecrement(&dword_6202B2E0) )
    {
      InterlockedDecrement(&dword_6202B2E0);
      v2 = dword_6203066C;
      if ( dword_6203066C )
      {
        sub_6200B940(dword_6203066C);
        sub_6200DC70(v2);
      }
      dword_6203066C = 0;
    }
    sub_6200DC70(v1);
  }
}

/* ===== ?SetTimerEvent@CMMTimer@@QAEPAXPAUHWND__@@IIJKH@Z ===== */
/* 6200C600..6200C63B  59 B */
int __thiscall CMMTimer::SetTimerEvent(
        CMMTimer *this,
        HWND a2,
        unsigned int a3,
        unsigned int a4,
        int a5,
        unsigned int a6,
        int a7)
{
  *(_DWORD *)this = sub_6200BE50(dword_6203066C, &a7, (int)a2, a3, a4, a5, a6, a7);
  return a7;
}

/* ===== ?SetTimerEvent@CMMTimer@@QAEPAXKH@Z ===== */
/* 6200C640..6200C667  39 B */
int __thiscall CMMTimer::SetTimerEvent(CMMTimer *this, unsigned int a2, int a3)
{
  *(_DWORD *)this = sub_6200BF80(dword_6203066C, &a3, a2, a3);
  return a3;
}

/* ===== ?ResetEventTime@CMMTimer@@QAEHPAXK@Z ===== */
/* 6200C670..6200C6A3  51 B */
int __thiscall CMMTimer::ResetEventTime(CMMTimer *this, void *a2, unsigned int a3)
{
  int v4; // eax

  v4 = sub_6200C090(dword_6203066C, (unsigned int)a2, a3);
  if ( v4 )
  {
    *(_DWORD *)this = v4;
    return 0;
  }
  else
  {
    *(_DWORD *)this = 0;
    return 1;
  }
}

/* ===== ?DeleteTimerEvent@CMMTimer@@QAEHPAX@Z ===== */
/* 6200C6B0..6200C6DE  46 B */
int __thiscall CMMTimer::DeleteTimerEvent(CMMTimer *this, void *a2)
{
  int v3; // eax

  v3 = sub_6200C160(dword_6203066C, (unsigned int)a2);
  if ( v3 )
  {
    *(_DWORD *)this = v3;
    return 0;
  }
  else
  {
    *(_DWORD *)this = 0;
    return 1;
  }
}

/* ===== ?ForceSignalEvent@CMMTimer@@QAEXPAX@Z ===== */
/* 6200C6E0..6200C6F9  25 B */
void __thiscall CMMTimer::ForceSignalEvent(CMMTimer *this, void *a2)
{
  *(_DWORD *)this = sub_6200C240(dword_6203066C, (unsigned int)a2);
}

/* ===== ?GetEventHandle@CMMTimer@@QAEPAXPAX@Z ===== */
/* 6200C700..6200C722  34 B */
void *__thiscall CMMTimer::GetEventHandle(CMMTimer *this, void *a2)
{
  *(_DWORD *)this = sub_6200C310(dword_6203066C, &a2, (unsigned int)a2);
  return a2;
}

/* ===== sub_6200C730 ===== */
/* 6200C730..6200C73E  14 B */
_DWORD *__thiscall sub_6200C730(_DWORD **this, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a2;
  *a2 = *this[1];
  return result;
}

/* ===== sub_6200C740 ===== */
/* 6200C740..6200C97E  574 B */
int __thiscall sub_6200C740(int this, int a2, _DWORD *a3)
{
  _DWORD *v4; // ebx
  bool v5; // al
  _DWORD *v6; // ecx
  _DWORD *v7; // esi
  _DWORD *v8; // ebp
  _DWORD *v9; // eax
  _DWORD *v10; // eax
  _DWORD *v11; // ebp
  int v12; // eax
  _DWORD *v13; // ecx
  _DWORD *v14; // eax
  _DWORD *v15; // esi
  _DWORD *v16; // eax
  _DWORD *v17; // edx
  _DWORD *v18; // ecx
  int v19; // ecx
  int result; // eax
  _DWORD *v21; // edx
  int v22; // edx
  int v23; // edx
  _DWORD *v24; // [esp+10h] [ebp-4h] BYREF

  v4 = a3;
  v5 = 1;
  v6 = *(_DWORD **)(this + 4);
  v7 = v6;
  v8 = (_DWORD *)v6[1];
  while ( v8 != (_DWORD *)dword_62030668 )
  {
    v7 = v8;
    v5 = *a3 < v8[3];
    if ( *a3 >= v8[3] )
      v8 = (_DWORD *)v8[2];
    else
      v8 = (_DWORD *)*v8;
  }
  if ( *(_BYTE *)(this + 8) )
  {
    v9 = (_DWORD *)sub_6200D2A0(v7, 0);
    a3 = v9;
    *v9 = dword_62030668;
    v9[2] = dword_62030668;
    sub_6200D320(v9 + 3, v4);
    v10 = *(_DWORD **)(this + 4);
    ++*(_DWORD *)(this + 12);
    if ( v7 == v10 || v8 != (_DWORD *)dword_62030668 || *v4 < v7[3] )
    {
      v13 = a3;
      *v7 = a3;
      v14 = *(_DWORD **)(this + 4);
      if ( v7 == v14 )
      {
        v14[1] = v13;
        *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = v13;
      }
      else if ( v7 == (_DWORD *)*v14 )
      {
        *v14 = a3;
      }
      v11 = a3;
    }
    else
    {
      v11 = a3;
      v7[2] = a3;
      v12 = *(_DWORD *)(this + 4);
      if ( v7 == *(_DWORD **)(v12 + 8) )
        *(_DWORD *)(v12 + 8) = v11;
    }
    v15 = v11;
    while ( v15 != *(_DWORD **)(*(_DWORD *)(this + 4) + 4) )
    {
      v16 = (_DWORD *)v15[1];
      if ( v16[4] )
        break;
      v17 = (_DWORD *)v16[1];
      v18 = (_DWORD *)*v17;
      if ( v16 == (_DWORD *)*v17 )
      {
        v19 = v17[2];
        if ( *(_DWORD *)(v19 + 16) )
        {
          if ( v15 == (_DWORD *)v16[2] )
          {
            v15 = (_DWORD *)v15[1];
            sub_6200D1E0(v16);
          }
          *(_DWORD *)(v15[1] + 16) = 1;
          *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 16) = 0;
          sub_6200D240(*(_DWORD *)(v15[1] + 4));
        }
        else
        {
          v16[4] = 1;
          *(_DWORD *)(v19 + 16) = 1;
          *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 16) = 0;
          v15 = *(_DWORD **)(v15[1] + 4);
        }
      }
      else if ( v18[4] )
      {
        if ( v15 == (_DWORD *)*v16 )
        {
          v15 = (_DWORD *)v15[1];
          sub_6200D240(v16);
        }
        *(_DWORD *)(v15[1] + 16) = 1;
        *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 16) = 0;
        sub_6200D1E0(*(_DWORD *)(v15[1] + 4));
      }
      else
      {
        v16[4] = 1;
        v18[4] = 1;
        *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 16) = 0;
        v15 = *(_DWORD **)(v15[1] + 4);
      }
    }
    *(_DWORD *)(*(_DWORD *)(*(_DWORD *)(this + 4) + 4) + 16) = 1;
    result = a2;
    *(_DWORD *)a2 = v11;
    *(_BYTE *)(a2 + 4) = 1;
  }
  else
  {
    v21 = v7;
    v24 = v7;
    if ( v5 )
    {
      if ( v7 == (_DWORD *)*v6 )
      {
        v22 = *(_DWORD *)sub_6200CED0(&a3, v8, v7, a3);
        result = a2;
        *(_DWORD *)a2 = v22;
        *(_BYTE *)(a2 + 4) = 1;
        return result;
      }
      sub_6200D2C0(&v24);
      v21 = v24;
    }
    if ( v21[3] >= *v4 )
    {
      result = a2;
      *(_DWORD *)a2 = v21;
      *(_BYTE *)(a2 + 4) = 0;
    }
    else
    {
      v23 = *(_DWORD *)sub_6200CED0(&a3, v8, v7, v4);
      result = a2;
      *(_DWORD *)a2 = v23;
      *(_BYTE *)(a2 + 4) = 1;
    }
  }
  return result;
}

/* ===== sub_6200C980 ===== */
/* 6200C980..6200CD7D  1021 B */
_DWORD *__thiscall sub_6200C980(_DWORD *this, _DWORD *a2, _DWORD *a3)
{
  _DWORD *v3; // edi
  _DWORD *v4; // esi
  _DWORD *v5; // ebx
  _DWORD *v6; // ebp
  _DWORD *v7; // eax
  _DWORD *i; // ecx
  _DWORD *v9; // edx
  _DWORD *v10; // ebp
  int v11; // eax
  _DWORD *v12; // eax
  int v13; // eax
  _DWORD *v14; // ecx
  int v15; // eax
  _DWORD *v16; // eax
  _DWORD *v17; // eax
  _DWORD *v18; // ecx
  _DWORD *v19; // eax
  int v20; // ebp
  _DWORD *j; // ecx
  _DWORD *v22; // eax
  int v23; // ecx
  _DWORD *v24; // eax
  int v25; // eax
  _DWORD *v26; // ecx
  int v27; // edx
  _DWORD *v28; // edx
  _DWORD *v29; // eax
  int v30; // ecx
  int v31; // edx
  int v32; // edx
  _DWORD *v33; // edx
  int v34; // ecx
  int v35; // edx
  int v36; // edx
  _DWORD *v37; // edx
  _DWORD *v38; // eax
  _DWORD *v39; // ecx
  int v40; // edx
  _DWORD *v41; // edx
  _DWORD *v42; // ecx
  int v43; // edx
  _DWORD *v44; // edx
  int v45; // edx
  int v46; // edx
  _DWORD *v47; // edx
  _DWORD *v48; // ecx
  _DWORD *result; // eax
  _DWORD *v51; // [esp+14h] [ebp-Ch]
  _DWORD *v52; // [esp+18h] [ebp-8h]
  char v53[4]; // [esp+1Ch] [ebp-4h] BYREF

  v3 = a3;
  sub_6200CD80(&a3);
  v4 = (_DWORD *)*v3;
  v5 = v3 + 2;
  v51 = v3;
  v6 = v3 + 2;
  if ( *v3 == dword_62030668 )
  {
    v4 = (_DWORD *)*v5;
  }
  else
  {
    v7 = (_DWORD *)*v5;
    if ( *v5 != dword_62030668 )
    {
      for ( i = (_DWORD *)*v7; i != (_DWORD *)dword_62030668; i = (_DWORD *)*i )
        v7 = i;
      v4 = (_DWORD *)v7[2];
      v6 = v7 + 2;
      v51 = v7;
    }
  }
  std::_Lockit::_Lockit((std::_Lockit *)v53);
  v9 = v51;
  if ( v51 == v3 )
  {
    v14 = this;
    v4[1] = v51[1];
    v15 = this[1];
    if ( *(_DWORD **)(v15 + 4) == v3 )
    {
      *(_DWORD *)(v15 + 4) = v4;
    }
    else
    {
      v16 = (_DWORD *)v3[1];
      if ( (_DWORD *)*v16 == v3 )
        *v16 = v4;
      else
        v16[2] = v4;
    }
    v17 = (_DWORD *)this[1];
    v52 = v17;
    if ( (_DWORD *)*v17 == v3 )
    {
      if ( *v5 == dword_62030668 )
      {
        *v17 = v3[1];
      }
      else
      {
        v18 = v4;
        if ( *v4 != dword_62030668 )
        {
          v19 = (_DWORD *)*v4;
          do
          {
            v18 = v19;
            v19 = (_DWORD *)*v19;
          }
          while ( v19 != (_DWORD *)dword_62030668 );
          v17 = v52;
        }
        *v17 = v18;
        v14 = this;
      }
    }
    v20 = v14[1];
    if ( *(_DWORD **)(v20 + 8) == v3 )
    {
      if ( *v3 == dword_62030668 )
      {
        j = (_DWORD *)v3[1];
      }
      else
      {
        v22 = (_DWORD *)v4[2];
        for ( j = v4; v22 != (_DWORD *)dword_62030668; v22 = (_DWORD *)v22[2] )
          j = v22;
      }
      *(_DWORD *)(v20 + 8) = j;
    }
    v10 = this;
  }
  else
  {
    *(_DWORD *)(*v3 + 4) = v51;
    *v51 = *v3;
    if ( v51 == (_DWORD *)*v5 )
    {
      v4[1] = v51;
    }
    else
    {
      v4[1] = v51[1];
      *(_DWORD *)v51[1] = v4;
      *v6 = *v5;
      *(_DWORD *)(*v5 + 4) = v51;
    }
    v10 = this;
    v11 = this[1];
    if ( *(_DWORD **)(v11 + 4) == v3 )
    {
      *(_DWORD *)(v11 + 4) = v51;
    }
    else
    {
      v12 = (_DWORD *)v3[1];
      if ( (_DWORD *)*v12 == v3 )
        *v12 = v51;
      else
        v12[2] = v51;
    }
    v51 = v3;
    v9[1] = v3[1];
    v13 = v9[4];
    v9[4] = v3[4];
    v3[4] = v13;
    v9 = v3;
  }
  if ( v9[4] == 1 )
  {
    for ( ; v4 != *(_DWORD **)(v10[1] + 4); v4 = (_DWORD *)v4[1] )
    {
      if ( v4[4] != 1 )
        break;
      v23 = v4[1];
      v24 = *(_DWORD **)v23;
      if ( v4 == *(_DWORD **)v23 )
      {
        v24 = *(_DWORD **)(v23 + 8);
        if ( !v24[4] )
        {
          v24[4] = 1;
          *(_DWORD *)(v4[1] + 16) = 0;
          v25 = v4[1];
          v26 = *(_DWORD **)(v25 + 8);
          *(_DWORD *)(v25 + 8) = *v26;
          if ( *v26 != dword_62030668 )
            *(_DWORD *)(*v26 + 4) = v25;
          v26[1] = *(_DWORD *)(v25 + 4);
          v27 = v10[1];
          if ( v25 == *(_DWORD *)(v27 + 4) )
          {
            *(_DWORD *)(v27 + 4) = v26;
          }
          else
          {
            v28 = *(_DWORD **)(v25 + 4);
            if ( v25 == *v28 )
              *v28 = v26;
            else
              v28[2] = v26;
          }
          *v26 = v25;
          *(_DWORD *)(v25 + 4) = v26;
          v24 = *(_DWORD **)(v4[1] + 8);
        }
        if ( *(_DWORD *)(*v24 + 16) != 1 || *(_DWORD *)(v24[2] + 16) != 1 )
        {
          if ( *(_DWORD *)(v24[2] + 16) == 1 )
          {
            *(_DWORD *)(*v24 + 16) = 1;
            v34 = *v24;
            v24[4] = 0;
            *v24 = *(_DWORD *)(v34 + 8);
            v35 = *(_DWORD *)(v34 + 8);
            if ( v35 != dword_62030668 )
              *(_DWORD *)(v35 + 4) = v24;
            *(_DWORD *)(v34 + 4) = v24[1];
            v36 = v10[1];
            if ( v24 == *(_DWORD **)(v36 + 4) )
            {
              *(_DWORD *)(v36 + 4) = v34;
            }
            else
            {
              v37 = (_DWORD *)v24[1];
              if ( v24 == (_DWORD *)v37[2] )
                v37[2] = v34;
              else
                *v37 = v34;
            }
            *(_DWORD *)(v34 + 8) = v24;
            v24[1] = v34;
            v24 = *(_DWORD **)(v4[1] + 8);
          }
          v24[4] = *(_DWORD *)(v4[1] + 16);
          *(_DWORD *)(v4[1] + 16) = 1;
          *(_DWORD *)(v24[2] + 16) = 1;
          v38 = (_DWORD *)v4[1];
          v39 = (_DWORD *)v38[2];
          v38[2] = *v39;
          if ( *v39 != dword_62030668 )
            *(_DWORD *)(*v39 + 4) = v38;
          v39[1] = v38[1];
          v40 = v10[1];
          if ( v38 == *(_DWORD **)(v40 + 4) )
          {
            *(_DWORD *)(v40 + 4) = v39;
            *v39 = v38;
          }
          else
          {
            v41 = (_DWORD *)v38[1];
            if ( v38 == (_DWORD *)*v41 )
              *v41 = v39;
            else
              v41[2] = v39;
            *v39 = v38;
          }
LABEL_100:
          v38[1] = v39;
          break;
        }
      }
      else
      {
        if ( !v24[4] )
        {
          v24[4] = 1;
          *(_DWORD *)(v4[1] + 16) = 0;
          v29 = (_DWORD *)v4[1];
          v30 = *v29;
          *v29 = *(_DWORD *)(*v29 + 8);
          v31 = *(_DWORD *)(v30 + 8);
          if ( v31 != dword_62030668 )
            *(_DWORD *)(v31 + 4) = v29;
          *(_DWORD *)(v30 + 4) = v29[1];
          v32 = v10[1];
          if ( v29 == *(_DWORD **)(v32 + 4) )
          {
            *(_DWORD *)(v32 + 4) = v30;
          }
          else
          {
            v33 = (_DWORD *)v29[1];
            if ( v29 == (_DWORD *)v33[2] )
              v33[2] = v30;
            else
              *v33 = v30;
          }
          *(_DWORD *)(v30 + 8) = v29;
          v29[1] = v30;
          v24 = *(_DWORD **)v4[1];
        }
        if ( *(_DWORD *)(v24[2] + 16) != 1 || *(_DWORD *)(*v24 + 16) != 1 )
        {
          if ( *(_DWORD *)(*v24 + 16) == 1 )
          {
            *(_DWORD *)(v24[2] + 16) = 1;
            v42 = (_DWORD *)v24[2];
            v24[4] = 0;
            v24[2] = *v42;
            if ( *v42 != dword_62030668 )
              *(_DWORD *)(*v42 + 4) = v24;
            v42[1] = v24[1];
            v43 = v10[1];
            if ( v24 == *(_DWORD **)(v43 + 4) )
            {
              *(_DWORD *)(v43 + 4) = v42;
            }
            else
            {
              v44 = (_DWORD *)v24[1];
              if ( v24 == (_DWORD *)*v44 )
                *v44 = v42;
              else
                v44[2] = v42;
            }
            *v42 = v24;
            v24[1] = v42;
            v24 = *(_DWORD **)v4[1];
          }
          v24[4] = *(_DWORD *)(v4[1] + 16);
          *(_DWORD *)(v4[1] + 16) = 1;
          *(_DWORD *)(*v24 + 16) = 1;
          v38 = (_DWORD *)v4[1];
          v39 = (_DWORD *)*v38;
          *v38 = *(_DWORD *)(*v38 + 8);
          v45 = v39[2];
          if ( v45 != dword_62030668 )
            *(_DWORD *)(v45 + 4) = v38;
          v39[1] = v38[1];
          v46 = v10[1];
          if ( v38 == *(_DWORD **)(v46 + 4) )
          {
            *(_DWORD *)(v46 + 4) = v39;
          }
          else
          {
            v47 = (_DWORD *)v38[1];
            if ( v38 == (_DWORD *)v47[2] )
              v47[2] = v39;
            else
              *v47 = v39;
          }
          v39[2] = v38;
          goto LABEL_100;
        }
      }
      v24[4] = 0;
    }
    v4[4] = 1;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)v53);
  sub_6200DC70(v51);
  v48 = a3;
  --v10[3];
  result = a2;
  *a2 = v48;
  return result;
}

/* ===== sub_6200CD80 ===== */
/* 6200CD80..6200CDC3  67 B */
_DWORD *__thiscall sub_6200CD80(void *this)
{
  _DWORD *v1; // edx
  _DWORD *result; // eax

  v1 = *(_DWORD **)(*(_DWORD *)this + 8);
  if ( v1 == (_DWORD *)dword_62030668 )
  {
    for ( result = *(_DWORD **)(*(_DWORD *)this + 4); *(_DWORD *)this == result[2]; result = (_DWORD *)result[1] )
      *(_DWORD *)this = result;
    if ( *(_DWORD **)(*(_DWORD *)this + 8) != result )
      *(_DWORD *)this = result;
  }
  else
  {
    for ( result = (_DWORD *)*v1; result != (_DWORD *)dword_62030668; result = (_DWORD *)*result )
      v1 = result;
    *(_DWORD *)this = v1;
  }
  return result;
}

/* ===== ?SetLastError@CMMTimer@@AAEXK@Z ===== */
/* 6200CDD0..6200CDD9  9 B */
void __thiscall CMMTimer::SetLastError(CMMTimer *this, unsigned int a2)
{
  *(_DWORD *)this = a2;
}

/* ===== ?ResetLastError@CMMTimer@@AAEXXZ ===== */
/* 6200CDE0..6200CDE7  7 B */
void __thiscall CMMTimer::ResetLastError(CMMTimer *this)
{
  *(_DWORD *)this = 0;
}

/* ===== ?GetLastError@CMMTimer@@QBEKXZ ===== */
/* 6200CDF0..6200CDF3  3 B */
unsigned int __thiscall CMMTimer::GetLastError(CMMTimer *this)
{
  return *(_DWORD *)this;
}

/* ===== sub_6200CE00 ===== */
/* 6200CE00..6200CE3C  60 B */
_DWORD *__thiscall sub_6200CE00(_DWORD *this, _DWORD *a2, _DWORD *a3)
{
  _DWORD *v3; // ecx
  _DWORD *v4; // eax
  _DWORD *result; // eax

  v3 = (_DWORD *)this[1];
  v4 = (_DWORD *)v3[1];
  if ( v4 == (_DWORD *)dword_62030668 )
  {
    result = a2;
    *a2 = v3;
  }
  else
  {
    do
    {
      if ( v4[3] >= *a3 )
      {
        v3 = v4;
        v4 = (_DWORD *)*v4;
      }
      else
      {
        v4 = (_DWORD *)v4[2];
      }
    }
    while ( v4 != (_DWORD *)dword_62030668 );
    result = a2;
    *a2 = v3;
  }
  return result;
}

/* ===== sub_6200CE40 ===== */
/* 6200CE40..6200CE7B  59 B */
int __stdcall sub_6200CE40(void *a1)
{
  int result; // eax
  void *v2; // edi
  _DWORD *v3; // esi

  result = dword_62030668;
  v2 = a1;
  v3 = a1;
  if ( a1 != (void *)dword_62030668 )
  {
    do
    {
      sub_6200CE40(v3[2]);
      v3 = (_DWORD *)*v3;
      sub_6200DC70(v2);
      result = dword_62030668;
      v2 = v3;
    }
    while ( v3 != (_DWORD *)dword_62030668 );
  }
  return result;
}

/* ===== ?Is@CTimeCounter@@ABEKK@Z ===== */
/* 6200CE80..6200CE8E  14 B */
unsigned int __thiscall CTimeCounter::Is(CTimeCounter *this, unsigned int a2)
{
  return a2 & CTimeCounter::ms_dwState;
}

/* ===== ?Set@CTimeCounter@@AAEXK@Z ===== */
/* 6200CE90..6200CEA5  21 B */
void __thiscall CTimeCounter::Set(CTimeCounter *this, unsigned int a2)
{
  CTimeCounter::ms_dwState |= a2;
}

/* ===== ?Reset@CTimeCounter@@AAEXK@Z ===== */
/* 6200CEB0..6200CEC7  23 B */
void __thiscall CTimeCounter::Reset(CTimeCounter *this, unsigned int a2)
{
  CTimeCounter::ms_dwState &= ~a2;
}

/* ===== sub_6200CED0 ===== */
/* 6200CED0..6200D135  613 B */
_DWORD *__thiscall sub_6200CED0(_DWORD *this, _DWORD *a2, int a3, _DWORD *a4, _DWORD *a5)
{
  _DWORD *v6; // ebp
  _DWORD *v7; // eax
  int v8; // eax
  _DWORD *v9; // eax
  _DWORD *v10; // eax
  _DWORD *v11; // ecx
  _DWORD *v12; // esi
  _DWORD *v13; // edx
  int v14; // edx
  _DWORD *v15; // ecx
  int v16; // edx
  _DWORD *v17; // edx
  _DWORD *v18; // ecx
  _DWORD *v19; // edx
  int v20; // esi
  int v21; // esi
  _DWORD *v22; // esi
  _DWORD *v23; // ecx
  int v24; // edx
  int v25; // edx
  _DWORD *v26; // edx
  int v27; // esi
  _DWORD *v28; // esi
  _DWORD *result; // eax

  v6 = (_DWORD *)sub_6200DBE0(0x14u);
  v6[1] = a4;
  v6[4] = 0;
  *v6 = dword_62030668;
  v6[2] = dword_62030668;
  sub_6200D320(v6 + 3, a5);
  v7 = (_DWORD *)this[1];
  ++this[3];
  if ( a4 == v7 || a3 != dword_62030668 || *a5 < a4[3] )
  {
    *a4 = v6;
    v9 = (_DWORD *)this[1];
    if ( a4 == v9 )
    {
      v9[1] = v6;
      *(_DWORD *)(this[1] + 8) = v6;
    }
    else if ( a4 == (_DWORD *)*v9 )
    {
      *v9 = v6;
    }
  }
  else
  {
    a4[2] = v6;
    v8 = this[1];
    if ( a4 == *(_DWORD **)(v8 + 8) )
      *(_DWORD *)(v8 + 8) = v6;
  }
  v10 = v6;
  while ( v10 != *(_DWORD **)(this[1] + 4) )
  {
    v11 = (_DWORD *)v10[1];
    if ( v11[4] )
      break;
    v12 = (_DWORD *)v11[1];
    v13 = (_DWORD *)*v12;
    if ( v11 == (_DWORD *)*v12 )
    {
      v14 = v12[2];
      if ( *(_DWORD *)(v14 + 16) )
      {
        if ( v10 == (_DWORD *)v11[2] )
        {
          v10 = (_DWORD *)v10[1];
          v15 = (_DWORD *)v11[2];
          v10[2] = *v15;
          if ( *v15 != dword_62030668 )
            *(_DWORD *)(*v15 + 4) = v10;
          v15[1] = v10[1];
          v16 = this[1];
          if ( v10 == *(_DWORD **)(v16 + 4) )
          {
            *(_DWORD *)(v16 + 4) = v15;
          }
          else
          {
            v17 = (_DWORD *)v10[1];
            if ( v10 == (_DWORD *)*v17 )
              *v17 = v15;
            else
              v17[2] = v15;
          }
          *v15 = v10;
          v10[1] = v15;
        }
        *(_DWORD *)(v10[1] + 16) = 1;
        *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 16) = 0;
        v18 = *(_DWORD **)(v10[1] + 4);
        v19 = (_DWORD *)*v18;
        *v18 = *(_DWORD *)(*v18 + 8);
        v20 = v19[2];
        if ( v20 != dword_62030668 )
          *(_DWORD *)(v20 + 4) = v18;
        v19[1] = v18[1];
        v21 = this[1];
        if ( v18 == *(_DWORD **)(v21 + 4) )
        {
          *(_DWORD *)(v21 + 4) = v19;
          v19[2] = v18;
        }
        else
        {
          v22 = (_DWORD *)v18[1];
          if ( v18 == (_DWORD *)v22[2] )
            v22[2] = v19;
          else
            *v22 = v19;
          v19[2] = v18;
        }
LABEL_51:
        v18[1] = v19;
        continue;
      }
      v11[4] = 1;
      *(_DWORD *)(v14 + 16) = 1;
      *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 16) = 0;
      v10 = *(_DWORD **)(v10[1] + 4);
    }
    else
    {
      if ( v13[4] )
      {
        if ( v10 == (_DWORD *)*v11 )
        {
          v10 = (_DWORD *)v10[1];
          v23 = (_DWORD *)*v11;
          *v10 = v23[2];
          v24 = v23[2];
          if ( v24 != dword_62030668 )
            *(_DWORD *)(v24 + 4) = v10;
          v23[1] = v10[1];
          v25 = this[1];
          if ( v10 == *(_DWORD **)(v25 + 4) )
          {
            *(_DWORD *)(v25 + 4) = v23;
          }
          else
          {
            v26 = (_DWORD *)v10[1];
            if ( v10 == (_DWORD *)v26[2] )
              v26[2] = v23;
            else
              *v26 = v23;
          }
          v23[2] = v10;
          v10[1] = v23;
        }
        *(_DWORD *)(v10[1] + 16) = 1;
        *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 16) = 0;
        v18 = *(_DWORD **)(v10[1] + 4);
        v19 = (_DWORD *)v18[2];
        v18[2] = *v19;
        if ( *v19 != dword_62030668 )
          *(_DWORD *)(*v19 + 4) = v18;
        v19[1] = v18[1];
        v27 = this[1];
        if ( v18 == *(_DWORD **)(v27 + 4) )
        {
          *(_DWORD *)(v27 + 4) = v19;
        }
        else
        {
          v28 = (_DWORD *)v18[1];
          if ( v18 == (_DWORD *)*v28 )
            *v28 = v19;
          else
            v28[2] = v19;
        }
        *v19 = v18;
        goto LABEL_51;
      }
      v11[4] = 1;
      v13[4] = 1;
      *(_DWORD *)(*(_DWORD *)(v10[1] + 4) + 16) = 0;
      v10 = *(_DWORD **)(v10[1] + 4);
    }
  }
  *(_DWORD *)(*(_DWORD *)(this[1] + 4) + 16) = 1;
  result = a2;
  *a2 = v6;
  return result;
}

/* ===== ?Start@CTimeCounter@@QAEXXZ ===== */
/* 6200D140..6200D146  6 B */
void __thiscall CTimeCounter::Start(CTimeCounter *this)
{
  (***(void (__thiscall ****)(_DWORD))this)(*(_DWORD *)this);
}

/* ===== ?Reset@CTimeCounter@@QAEXXZ ===== */
/* 6200D150..6200D157  7 B */
void __thiscall CTimeCounter::Reset(CTimeCounter *this)
{
  (*(void (__thiscall **)(_DWORD))(**(_DWORD **)this + 4))(*(_DWORD *)this);
}

/* ===== ?Stop@CTimeCounter@@QAEXXZ ===== */
/* 6200D160..6200D167  7 B */
void __thiscall CTimeCounter::Stop(CTimeCounter *this)
{
  (*(void (__thiscall **)(_DWORD))(**(_DWORD **)this + 8))(*(_DWORD *)this);
}

/* ===== ?GetTime@CTimeCounter@@QAEMXZ ===== */
/* 6200D170..6200D177  7 B */
void __thiscall CTimeCounter::GetTime(CTimeCounter *this)
{
  (*(void (__thiscall **)(_DWORD))(**(_DWORD **)this + 12))(*(_DWORD *)this);
}

/* ===== ?GetElapsedTime@CTimeCounter@@QAEMXZ ===== */
/* 6200D180..6200D187  7 B */
void __thiscall CTimeCounter::GetElapsedTime(CTimeCounter *this)
{
  (*(void (__thiscall **)(_DWORD))(**(_DWORD **)this + 16))(*(_DWORD *)this);
}

/* ===== ?GetAbsoluteTime@CTimeCounter@@QAEMXZ ===== */
/* 6200D190..6200D197  7 B */
void __thiscall CTimeCounter::GetAbsoluteTime(CTimeCounter *this)
{
  (*(void (__thiscall **)(_DWORD))(**(_DWORD **)this + 20))(*(_DWORD *)this);
}

/* ===== ?GetTimerType@CTimeCounter@@QBE?AW4CTIMECOUNTER_TYPE@@XZ ===== */
/* 6200D1A0..6200D1A4  4 B */
int __thiscall CTimeCounter::GetTimerType(_DWORD *this)
{
  return this[1];
}

/* ===== ?SetDefaultTimerType@CTimeCounter@@SAHW4CTIMECOUNTER_TYPE@@@Z ===== */
/* 6200D1B0..6200D1CB  27 B */
int __cdecl CTimeCounter::SetDefaultTimerType(int a1)
{
  int result; // eax

  result = a1;
  CTimeCounter::ms_DefaultType = a1;
  if ( a1 == 0x7FFFFFFF )
    CTimeCounter::ms_DefaultType = 1;
  return result;
}

/* ===== ??_FCTimeCounter@@QAEXXZ ===== */
/* 6200D1D0..6200D1DB  11 B */
void __thiscall CTimeCounter::`default constructor closure'(CTimeCounter *this)
{
  CTimeCounter::CTimeCounter(this, 0x7FFFFFFF);
}

/* ===== sub_6200D1E0 ===== */
/* 6200D1E0..6200D232  82 B */
_DWORD *__thiscall sub_6200D1E0(_DWORD *this, int a2)
{
  _DWORD *result; // eax
  int v3; // ecx
  _DWORD *v4; // ecx

  result = *(_DWORD **)(a2 + 8);
  *(_DWORD *)(a2 + 8) = *result;
  if ( *result != dword_62030668 )
    *(_DWORD *)(*result + 4) = a2;
  result[1] = *(_DWORD *)(a2 + 4);
  v3 = this[1];
  if ( a2 == *(_DWORD *)(v3 + 4) )
  {
    *(_DWORD *)(v3 + 4) = result;
    *result = a2;
    *(_DWORD *)(a2 + 4) = result;
  }
  else
  {
    v4 = *(_DWORD **)(a2 + 4);
    if ( a2 == *v4 )
      *v4 = result;
    else
      v4[2] = result;
    *result = a2;
    *(_DWORD *)(a2 + 4) = result;
  }
  return result;
}

/* ===== sub_6200D240 ===== */
/* 6200D240..6200D296  86 B */
int __thiscall sub_6200D240(_DWORD *this, _DWORD *a2)
{
  int result; // eax
  int v3; // esi
  int v4; // ecx
  _DWORD *v5; // ecx

  result = *a2;
  *a2 = *(_DWORD *)(*a2 + 8);
  v3 = *(_DWORD *)(result + 8);
  if ( v3 != dword_62030668 )
    *(_DWORD *)(v3 + 4) = a2;
  *(_DWORD *)(result + 4) = a2[1];
  v4 = this[1];
  if ( a2 == *(_DWORD **)(v4 + 4) )
  {
    *(_DWORD *)(v4 + 4) = result;
    *(_DWORD *)(result + 8) = a2;
    a2[1] = result;
  }
  else
  {
    v5 = (_DWORD *)a2[1];
    if ( a2 == (_DWORD *)v5[2] )
      v5[2] = result;
    else
      *v5 = result;
    *(_DWORD *)(result + 8) = a2;
    a2[1] = result;
  }
  return result;
}

/* ===== sub_6200D2A0 ===== */
/* 6200D2A0..6200D2BB  27 B */
int __stdcall sub_6200D2A0(int a1, int a2)
{
  int result; // eax

  result = sub_6200DBE0(0x14u);
  *(_DWORD *)(result + 4) = a1;
  *(_DWORD *)(result + 16) = a2;
  return result;
}

/* ===== sub_6200D2C0 ===== */
/* 6200D2C0..6200D311  81 B */
_DWORD *__thiscall sub_6200D2C0(void *this)
{
  _DWORD *v1; // eax
  _DWORD *result; // eax
  _DWORD *v3; // edx

  v1 = *(_DWORD **)this;
  if ( *(_DWORD *)(*(_DWORD *)this + 16) || *(_DWORD **)(v1[1] + 4) != v1 )
  {
    v3 = (_DWORD *)*v1;
    if ( *v1 == dword_62030668 )
    {
      for ( result = (_DWORD *)v1[1]; *(_DWORD *)this == *result; result = (_DWORD *)result[1] )
        *(_DWORD *)this = result;
      *(_DWORD *)this = result;
    }
    else
    {
      for ( result = (_DWORD *)v3[2]; result != (_DWORD *)dword_62030668; result = (_DWORD *)result[2] )
        v3 = result;
      *(_DWORD *)this = v3;
    }
  }
  else
  {
    result = (_DWORD *)v1[2];
    *(_DWORD *)this = result;
  }
  return result;
}

/* ===== sub_6200D320 ===== */
/* 6200D320..6200D331  17 B */
_DWORD *__cdecl sub_6200D320(_DWORD *a1, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a1;
  if ( a1 )
    *a1 = *a2;
  return result;
}

/* ===== sub_6200D340 ===== */
/* 6200D340..6200D345  5 B */
// attributes: thunk
int sub_6200D340()
{
  return sub_6200D350();
}

/* ===== sub_6200D350 ===== */
/* 6200D350..6200D38C  60 B */
DWORD sub_6200D350()
{
  DWORD result; // eax
  LARGE_INTEGER Frequency; // [esp+0h] [ebp-8h] BYREF

  if ( QueryPerformanceFrequency(&Frequency) )
  {
    result = Frequency.LowPart;
    qword_62030670 = Frequency.QuadPart;
  }
  else
  {
    result = 0;
    qword_62030670 = 0;
  }
  return result;
}

/* ===== sub_6200D390 ===== */
/* 6200D390..6200D3AD  29 B */
_DWORD *__thiscall sub_6200D390(_DWORD *this)
{
  _DWORD *result; // eax

  result = this;
  this[2] = 0;
  this[4] = 0;
  this[6] = 0;
  this[3] = 0;
  this[5] = 0;
  this[7] = 0;
  *this = off_62026310;
  return result;
}

/* ===== sub_6200D3B0 ===== */
/* 6200D3B0..6200D403  83 B */
int __thiscall sub_6200D3B0(int this)
{
  int result; // eax
  DWORD LowPart; // eax
  DWORD v4; // edx
  LONG HighPart; // ecx
  bool v6; // cf
  DWORD v7; // eax
  int v8; // edx
  LARGE_INTEGER PerformanceCount; // [esp+4h] [ebp-8h] BYREF

  result = HIDWORD(qword_62030670) | qword_62030670;
  if ( qword_62030670 )
  {
    QueryPerformanceCounter(&PerformanceCount);
    LowPart = PerformanceCount.LowPart;
    v4 = *(_DWORD *)(this + 8);
    HighPart = PerformanceCount.HighPart;
    *(_DWORD *)(this + 16) = PerformanceCount.LowPart;
    v6 = LowPart < v4;
    v7 = LowPart - v4;
    v8 = *(_DWORD *)(this + 12);
    *(_DWORD *)(this + 20) = HighPart;
    *(_QWORD *)(this + 24) += __PAIR64__(HighPart - ((unsigned int)v6 + v8), v7);
    result = 0;
    *(_DWORD *)(this + 8) = 0;
    *(_DWORD *)(this + 12) = 0;
  }
  return result;
}

/* ===== sub_6200D410 ===== */
/* 6200D410..6200D459  73 B */
int __thiscall sub_6200D410(_DWORD *this)
{
  int result; // eax
  int v3; // edx
  int v4; // edi
  LONG HighPart; // ecx
  LARGE_INTEGER PerformanceCount; // [esp+4h] [ebp-8h] BYREF

  result = HIDWORD(qword_62030670) | qword_62030670;
  if ( qword_62030670 )
  {
    QueryPerformanceCounter(&PerformanceCount);
    result = PerformanceCount.LowPart;
    v3 = this[2];
    v4 = this[3];
    HighPart = PerformanceCount.HighPart;
    this[4] = PerformanceCount.LowPart;
    this[6] = result;
    this[5] = HighPart;
    this[7] = HighPart;
    if ( v4 | v3 )
    {
      this[2] = result;
      this[3] = HighPart;
    }
  }
  return result;
}

/* ===== sub_6200D460 ===== */
/* 6200D460..6200D497  55 B */
int __thiscall sub_6200D460(_DWORD *this)
{
  int result; // eax
  LONG HighPart; // ecx
  LARGE_INTEGER PerformanceCount; // [esp+4h] [ebp-8h] BYREF

  result = HIDWORD(qword_62030670) | qword_62030670;
  if ( qword_62030670 )
  {
    QueryPerformanceCounter(&PerformanceCount);
    HighPart = PerformanceCount.HighPart;
    result = PerformanceCount.LowPart;
    this[4] = PerformanceCount.LowPart;
    this[2] = result;
    this[5] = HighPart;
    this[3] = HighPart;
  }
  return result;
}

/* ===== sub_6200D4A0 ===== */
/* 6200D4A0..6200D4FE  94 B */
double __thiscall sub_6200D4A0(_QWORD *this)
{
  LARGE_INTEGER PerformanceCount; // [esp+4h] [ebp-8h] BYREF

  if ( !qword_62030670 || this[1] )
    return 0.0;
  QueryPerformanceCounter(&PerformanceCount);
  return (double)(PerformanceCount.QuadPart - this[3]) / (double)qword_62030670;
}

/* ===== sub_6200D500 ===== */
/* 6200D500..6200D56C  108 B */
double __thiscall sub_6200D500(int this)
{
  DWORD LowPart; // eax
  DWORD v3; // ecx
  int v4; // ebx
  bool v5; // cf
  DWORD v6; // edx
  LONG HighPart; // ecx
  double QuadPart; // st7
  double v9; // st6
  LARGE_INTEGER PerformanceCount; // [esp+4h] [ebp-8h] BYREF

  if ( !qword_62030670 || *(_QWORD *)(this + 8) )
    return 0.0;
  QueryPerformanceCounter(&PerformanceCount);
  LowPart = PerformanceCount.LowPart;
  v3 = *(_DWORD *)(this + 16);
  v4 = *(_DWORD *)(this + 20);
  v5 = PerformanceCount.LowPart < v3;
  v6 = PerformanceCount.LowPart - v3;
  HighPart = PerformanceCount.HighPart;
  PerformanceCount.LowPart = v6;
  PerformanceCount.HighPart -= v5 + v4;
  QuadPart = (double)PerformanceCount.QuadPart;
  v9 = (double)qword_62030670;
  *(_DWORD *)(this + 16) = LowPart;
  *(_DWORD *)(this + 20) = HighPart;
  return QuadPart / v9;
}

/* ===== sub_6200D570 ===== */
/* 6200D570..6200D5A7  55 B */
double sub_6200D570()
{
  LARGE_INTEGER PerformanceCount; // [esp+0h] [ebp-8h] BYREF

  if ( !qword_62030670 )
    return 0.0;
  QueryPerformanceCounter(&PerformanceCount);
  return (double)PerformanceCount.QuadPart / (double)qword_62030670;
}

/* ===== sub_6200D5B0 ===== */
/* 6200D5B0..6200D5CD  29 B */
_DWORD *__thiscall sub_6200D5B0(_DWORD *this)
{
  _DWORD *result; // eax

  result = this;
  this[2] = 0;
  this[4] = 0;
  this[6] = 0;
  this[3] = 0;
  this[5] = 0;
  this[7] = 0;
  *this = off_6202632C;
  return result;
}

/* ===== sub_6200D5D0 ===== */
/* 6200D5D0..6200D607  55 B */
int __thiscall sub_6200D5D0(int this)
{
  int result; // eax
  double v3; // st7
  double v4; // st7
  __int64 Time; // [esp+4h] [ebp-8h]

  Time = timeGetTime();
  result = 0;
  v3 = (double)Time * 0.001;
  *(double *)(this + 8) = v3;
  v4 = v3 - *(double *)(this + 24);
  *(_DWORD *)(this + 24) = 0;
  *(_DWORD *)(this + 28) = 0;
  *(double *)(this + 16) = v4 + *(double *)(this + 16);
  return result;
}

/* ===== sub_6200D610 ===== */
/* 6200D610..6200D657  71 B */
void __thiscall sub_6200D610(double *this)
{
  double v2; // st7

  v2 = (double)timeGetTime() * 0.001;
  this[1] = v2;
  this[2] = v2;
  if ( 0.0 != this[3] )
    this[3] = v2;
}

/* ===== sub_6200D660 ===== */
/* 6200D660..6200D68D  45 B */
DWORD __thiscall sub_6200D660(double *this)
{
  DWORD result; // eax
  double v3; // st7

  result = timeGetTime();
  v3 = (double)result * 0.001;
  this[1] = v3;
  this[3] = v3;
  return result;
}

/* ===== sub_6200D690 ===== */
/* 6200D690..6200D6D5  69 B */
double __thiscall sub_6200D690(double *this)
{
  if ( 0.0 == this[3] )
    return (double)timeGetTime() * 0.001 - this[2];
  else
    return 0.0;
}

/* ===== sub_6200D6E0 ===== */
/* 6200D6E0..6200D732  82 B */
double __thiscall sub_6200D6E0(double *this)
{
  double v2; // st7
  double v4; // [esp+4h] [ebp-8h]

  if ( 0.0 != this[3] )
    return 0.0;
  v2 = (double)timeGetTime() * 0.001;
  v4 = v2 - this[1];
  this[1] = v2;
  return v4;
}

/* ===== sub_6200D740 ===== */
/* 6200D740..6200D763  35 B */
double sub_6200D740()
{
  return (double)timeGetTime() * 0.001;
}

/* ===== ??0CTimeCounter@@QAE@W4CTIMECOUNTER_TYPE@@@Z ===== */
/* 6200D770..6200D78B  27 B */
_DWORD *__thiscall CTimeCounter::CTimeCounter(_DWORD *this, int a2)
{
  *this = 0;
  *this = CTimeCounter::CreateTimer(a2);
  return this;
}

/* ===== ??1CTimeCounter@@QAE@XZ ===== */
/* 6200D790..6200D79A  10 B */
void __thiscall CTimeCounter::~CTimeCounter(LPVOID *this)
{
  sub_6200DC70(*this);
}

/* ===== ?CreateTimer@CTimeCounter@@AAEPAVCTimer@AdmTimer@@W4CTIMECOUNTER_TYPE@@@Z ===== */
/* 6200D7A0..6200D8BB  283 B */
_DWORD *__thiscall CTimeCounter::CreateTimer(_DWORD *this, int a2)
{
  HANDLE CurrentProcess; // eax
  int i; // eax
  HANDLE CurrentThread; // eax
  int v6; // esi
  int v7; // eax
  _DWORD *v9; // eax
  _DWORD *v10; // eax
  unsigned int v11; // eax
  DWORD_PTR v12; // [esp-4h] [ebp-3Ch]
  ULONG_PTR ProcessAffinityMask; // [esp+8h] [ebp-30h] BYREF
  LARGE_INTEGER SystemAffinityMask; // [esp+Ch] [ebp-2Ch] BYREF
  _SYSTEM_INFO SystemInfo; // [esp+14h] [ebp-24h] BYREF

  GetSystemInfo(&SystemInfo);
  if ( SystemInfo.dwNumberOfProcessors > 1 )
  {
    CurrentProcess = GetCurrentProcess();
    if ( GetProcessAffinityMask(CurrentProcess, &ProcessAffinityMask, &SystemAffinityMask.LowPart) )
    {
      for ( i = 1; (i & ProcessAffinityMask) == 0; i *= 2 )
        ;
      v12 = i;
      CurrentThread = GetCurrentThread();
      SetThreadAffinityMask(CurrentThread, v12);
    }
  }
  v6 = a2;
  if ( a2 == 0x7FFFFFFF )
    v6 = CTimeCounter::ms_DefaultType;
  if ( (CTimeCounter::ms_dwState & 1) != 0 )
  {
    if ( v6 )
    {
      if ( v6 == 1 )
        this[1] = 1;
    }
    else if ( (CTimeCounter::ms_dwState & 2) != 0 )
    {
      this[1] = 0;
    }
    v7 = this[1];
    if ( v7 )
    {
      if ( v7 == 1 )
      {
        v9 = (_DWORD *)sub_6200DBE0(0x20u);
        if ( v9 )
          return sub_6200D5B0(v9);
      }
      return 0;
    }
    v10 = (_DWORD *)sub_6200DBE0(0x20u);
    if ( !v10 )
      return 0;
    return sub_6200D390(v10);
  }
  else
  {
    CTimeCounter::ms_dwState |= 1u;
    if ( QueryPerformanceFrequency(&SystemAffinityMask) )
    {
      v11 = CTimeCounter::ms_dwState;
      LOBYTE(v11) = CTimeCounter::ms_dwState | 2;
      CTimeCounter::ms_dwState = v11;
      this[1] = 0;
    }
    return (_DWORD *)CTimeCounter::CreateTimer(v6);
  }
}

/* ===== ?Logging@@YAXPBD@Z ===== */
/* 6200D8C0..6200D8FD  61 B */
void __cdecl Logging(LPCSTR lpString)
{
  if ( (byte_62030681 & 1) == 0 )
  {
    byte_62030681 |= 1u;
    CLog::CLog((CLog *)&byte_62030680);
    atexit(unknown_libname_2);
  }
  CLog::Logging((CLog *)&byte_62030680, lpString);
}

/* ===== unknown_libname_2 ===== */
/* 6200D900..6200D90A  10 B */
// Microsoft VisualC 2-14/net runtime
void __cdecl unknown_libname_2()
{
  CLog::~CLog((CLog *)&byte_62030680);
}

/* ===== ?FlushDebugStr@@YAXXZ ===== */
/* 6200D910..6200D922  18 B */
void __cdecl FlushDebugStr()
{
  if ( CLog::ms_hFile != (HANDLE)-1 )
    FlushFileBuffers(CLog::ms_hFile);
}

/* ===== sub_6200D930 ===== */
/* 6200D930..6200D93A  10 B */
void sub_6200D930()
{
  sub_6200D940();
  JUMPOUT(0x6200D950);
}

/* ===== sub_6200D940 ===== */
/* 6200D940..6200DBDA  666 B */
int *sub_6200D940()
{
  char *v0; // eax
  char *v1; // edx
  char *v2; // eax
  char *v3; // ecx
  char *v4; // eax
  char *v5; // ecx
  char *v6; // eax
  char *v7; // ecx
  char *v8; // eax
  char *v9; // ecx
  char *v10; // eax
  char *v11; // ecx

  dword_62030688[0] = (int)&off_62026358;
  InitializeCriticalSection((LPCRITICAL_SECTION)&dword_62030688[1]);
  v0 = (char *)malloc(0x10000u);
  v1 = v0 + 65504;
  dword_62030688[7] = (int)v0;
  dword_62030688[8] = (int)v0;
  do
  {
    *((_DWORD *)v0 + 7) = v0 + 32;
    v0 += 32;
  }
  while ( v0 != v1 );
  *((_DWORD *)v0 + 7) = 0;
  dword_620306AC[0] = (int)&off_6202635C;
  InitializeCriticalSection((LPCRITICAL_SECTION)&dword_620306AC[1]);
  v2 = (char *)malloc(0x40000u);
  v3 = v2 + 262080;
  dword_620306AC[7] = (int)v2;
  dword_620306AC[8] = (int)v2;
  do
  {
    *((_DWORD *)v2 + 15) = v2 + 64;
    v2 += 64;
  }
  while ( v2 != v3 );
  *((_DWORD *)v2 + 15) = 0;
  dword_620306D0[0] = (int)&off_62026360;
  InitializeCriticalSection((LPCRITICAL_SECTION)&dword_620306D0[1]);
  v4 = (char *)malloc(0x80000u);
  v5 = v4 + 523776;
  dword_620306D0[7] = (int)v4;
  dword_620306D0[8] = (int)v4;
  do
  {
    *((_DWORD *)v4 + 127) = v4 + 512;
    v4 += 512;
  }
  while ( v4 != v5 );
  *((_DWORD *)v4 + 127) = 0;
  dword_620306F4[0] = (int)&off_62026364;
  InitializeCriticalSection((LPCRITICAL_SECTION)&dword_620306F4[1]);
  v6 = (char *)malloc(0x10000u);
  v7 = v6 + 63488;
  dword_620306F4[7] = (int)v6;
  dword_620306F4[8] = (int)v6;
  do
  {
    *((_DWORD *)v6 + 511) = v6 + 2048;
    v6 += 2048;
  }
  while ( v6 != v7 );
  *((_DWORD *)v6 + 511) = 0;
  dword_62030718[0] = (int)&off_62026368;
  InitializeCriticalSection((LPCRITICAL_SECTION)&dword_62030718[1]);
  v8 = (char *)malloc(0x40000u);
  v9 = v8 + 258048;
  dword_62030718[7] = (int)v8;
  dword_62030718[8] = (int)v8;
  do
  {
    *((_DWORD *)v8 + 1023) = v8 + 4096;
    v8 += 4096;
  }
  while ( v8 != v9 );
  *((_DWORD *)v8 + 1023) = 0;
  dword_6203073C[0] = (int)&off_6202636C;
  InitializeCriticalSection((LPCRITICAL_SECTION)&dword_6203073C[1]);
  v10 = (char *)malloc(0x100000u);
  v11 = v10 + 1032192;
  dword_6203073C[7] = (int)v10;
  dword_6203073C[8] = (int)v10;
  do
  {
    *((_DWORD *)v10 + 4095) = v10 + 0x4000;
    v10 += 0x4000;
  }
  while ( v10 != v11 );
  *((_DWORD *)v10 + 4095) = 0;
  return dword_62030688;
}

/* ===== sub_6200DBE0 ===== */
/* 6200DBE0..6200DC6A  138 B */
void *__cdecl sub_6200DBE0(size_t Size)
{
  void *result; // eax

  if ( Size <= 0x20 )
  {
    result = (void *)sub_6200DD00(Size);
    goto LABEL_13;
  }
  if ( Size <= 0x40 )
  {
    result = (void *)sub_6200DDA0(Size);
    goto LABEL_13;
  }
  if ( Size <= 0x200 )
  {
    result = (void *)sub_6200DE40(Size);
    goto LABEL_13;
  }
  if ( Size <= 0x800 )
  {
    result = (void *)sub_6200DEF0(Size);
    goto LABEL_13;
  }
  if ( Size <= 0x1000 )
  {
    result = (void *)sub_6200DFA0(Size);
    goto LABEL_13;
  }
  if ( Size <= 0x4000 )
  {
    result = (void *)sub_6200E050(Size);
LABEL_13:
    if ( result )
      return result;
  }
  return malloc(Size);
}

/* ===== sub_6200DC70 ===== */
/* 6200DC70..6200DCDE  110 B */
void __cdecl sub_6200DC70(LPVOID lpMem)
{
  if ( lpMem
    && sub_6200DD40(lpMem)
    && sub_6200DDE0(lpMem)
    && sub_6200DE90(lpMem)
    && sub_6200DF40(lpMem)
    && sub_6200DFF0(lpMem) )
  {
    if ( sub_6200E0A0(lpMem) )
      sub_62017455(lpMem);
  }
}

/* ===== _DllMain@12 ===== */
/* 6200DCE0..6200DCFA  26 B */
BOOL __stdcall DllMain(HINSTANCE hinstDLL, DWORD fdwReason, LPVOID lpvReserved)
{
  if ( fdwReason == 1 )
    OutputDebugStringA(OutputString);
  return 1;
}

/* ===== sub_6200DD00 ===== */
/* 6200DD00..6200DD3D  61 B */
int __thiscall sub_6200DD00(int this, unsigned int a2)
{
  int v3; // ebx

  if ( a2 > 0x20 || !*(_DWORD *)(this + 32) )
    return 0;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  v3 = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = *(_DWORD *)(v3 + 28);
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return v3;
}

/* ===== sub_6200DD40 ===== */
/* 6200DD40..6200DD94  84 B */
int __thiscall sub_6200DD40(int this, unsigned int a2)
{
  unsigned int v3; // ecx
  div_t v4; // rax

  v3 = *(_DWORD *)(this + 28);
  if ( a2 < v3 )
    return -1;
  v4 = div(a2 - v3, 32);
  if ( v4.rem || v4.quot >= 2048 )
    return -1;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  *(_DWORD *)(a2 + 28) = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = a2;
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return 0;
}

/* ===== sub_6200DDA0 ===== */
/* 6200DDA0..6200DDDD  61 B */
int __thiscall sub_6200DDA0(int this, unsigned int a2)
{
  int v3; // ebx

  if ( a2 > 0x40 || !*(_DWORD *)(this + 32) )
    return 0;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  v3 = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = *(_DWORD *)(v3 + 60);
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return v3;
}

/* ===== sub_6200DDE0 ===== */
/* 6200DDE0..6200DE34  84 B */
int __thiscall sub_6200DDE0(int this, unsigned int a2)
{
  unsigned int v3; // ecx
  div_t v4; // rax

  v3 = *(_DWORD *)(this + 28);
  if ( a2 < v3 )
    return -1;
  v4 = div(a2 - v3, 64);
  if ( v4.rem || v4.quot >= 4096 )
    return -1;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  *(_DWORD *)(a2 + 60) = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = a2;
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return 0;
}

/* ===== sub_6200DE40 ===== */
/* 6200DE40..6200DE82  66 B */
int __thiscall sub_6200DE40(int this, unsigned int a2)
{
  int v3; // ebx

  if ( a2 > 0x200 || !*(_DWORD *)(this + 32) )
    return 0;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  v3 = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = *(_DWORD *)(v3 + 508);
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return v3;
}

/* ===== sub_6200DE90 ===== */
/* 6200DE90..6200DEEA  90 B */
int __thiscall sub_6200DE90(int this, unsigned int a2)
{
  unsigned int v3; // ecx
  div_t v4; // rax

  v3 = *(_DWORD *)(this + 28);
  if ( a2 < v3 )
    return -1;
  v4 = div(a2 - v3, 512);
  if ( v4.rem || v4.quot >= 1024 )
    return -1;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  *(_DWORD *)(a2 + 508) = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = a2;
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return 0;
}

/* ===== sub_6200DEF0 ===== */
/* 6200DEF0..6200DF32  66 B */
int __thiscall sub_6200DEF0(int this, unsigned int a2)
{
  int v3; // ebx

  if ( a2 > 0x800 || !*(_DWORD *)(this + 32) )
    return 0;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  v3 = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = *(_DWORD *)(v3 + 2044);
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return v3;
}

/* ===== sub_6200DF40 ===== */
/* 6200DF40..6200DF98  88 B */
int __thiscall sub_6200DF40(int this, unsigned int a2)
{
  unsigned int v3; // ecx
  div_t v4; // rax

  v3 = *(_DWORD *)(this + 28);
  if ( a2 < v3 )
    return -1;
  v4 = div(a2 - v3, 2048);
  if ( v4.rem || v4.quot >= 32 )
    return -1;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  *(_DWORD *)(a2 + 2044) = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = a2;
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return 0;
}

/* ===== sub_6200DFA0 ===== */
/* 6200DFA0..6200DFE2  66 B */
int __thiscall sub_6200DFA0(int this, unsigned int a2)
{
  int v3; // ebx

  if ( a2 > 0x1000 || !*(_DWORD *)(this + 32) )
    return 0;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  v3 = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = *(_DWORD *)(v3 + 4092);
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return v3;
}

/* ===== sub_6200DFF0 ===== */
/* 6200DFF0..6200E048  88 B */
int __thiscall sub_6200DFF0(int this, unsigned int a2)
{
  unsigned int v3; // ecx
  div_t v4; // rax

  v3 = *(_DWORD *)(this + 28);
  if ( a2 < v3 )
    return -1;
  v4 = div(a2 - v3, 4096);
  if ( v4.rem || v4.quot >= 64 )
    return -1;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  *(_DWORD *)(a2 + 4092) = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = a2;
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return 0;
}

/* ===== sub_6200E050 ===== */
/* 6200E050..6200E092  66 B */
int __thiscall sub_6200E050(int this, unsigned int a2)
{
  int v3; // ebx

  if ( a2 > 0x4000 || !*(_DWORD *)(this + 32) )
    return 0;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  v3 = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = *(_DWORD *)(v3 + 16380);
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return v3;
}

/* ===== sub_6200E0A0 ===== */
/* 6200E0A0..6200E0F8  88 B */
int __thiscall sub_6200E0A0(int this, unsigned int a2)
{
  unsigned int v3; // ecx
  div_t v4; // rax

  v3 = *(_DWORD *)(this + 28);
  if ( a2 < v3 )
    return -1;
  v4 = div(a2 - v3, 0x4000);
  if ( v4.rem || v4.quot >= 64 )
    return -1;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  *(_DWORD *)(a2 + 16380) = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = a2;
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return 0;
}

/* ===== sub_6200E280 ===== */
/* 6200E280..6200E2B5  53 B */
unsigned int __cdecl sub_6200E280(unsigned int a1, unsigned __int8 *a2, int a3)
{
  unsigned int result; // eax
  int v4; // esi

  result = a1;
  if ( a3 - 1 >= 0 )
  {
    v4 = a3;
    do
    {
      result = dword_6202B320[(unsigned __int8)result ^ *a2++] ^ (result >> 8);
      --v4;
    }
    while ( v4 );
  }
  return result;
}

/* ===== sub_6200E2C0 ===== */
/* 6200E2C0..6200E3EE  302 B */
int __cdecl sub_6200E2C0(unsigned int a1, unsigned __int8 *a2, unsigned int a3)
{
  unsigned __int8 *v3; // esi
  unsigned int v4; // ecx
  unsigned int v5; // edi
  unsigned int i; // ebx
  int v8; // eax
  unsigned int v9; // ebp
  int v10; // edx
  int v11; // ecx
  int v12; // edi
  int v13; // ecx
  int v14; // edi
  int v15; // ecx
  int v16; // edi
  int v17; // ecx
  int v18; // edi
  int v19; // ecx
  int v20; // edi
  int v21; // ecx
  int v22; // edi
  int v23; // ecx
  int v24; // edi
  int v25; // ecx
  int v26; // edi
  int v27; // ecx
  int v28; // edi
  int v29; // ecx
  int v30; // edi
  int v31; // ecx
  int v32; // edi
  int v33; // ecx
  int v34; // edi
  int v35; // ecx
  int v36; // edi
  int v37; // ecx
  int v38; // edi
  int v39; // ecx
  int v40; // edi

  v3 = a2;
  v4 = (unsigned __int16)a1;
  v5 = HIWORD(a1);
  if ( !a2 )
    return 1;
  for ( i = a3; i; v5 %= 0xFFF1u )
  {
    v8 = i;
    if ( i >= 0x15B0 )
      v8 = 5552;
    i -= v8;
    if ( v8 >= 16 )
    {
      v9 = (unsigned int)v8 >> 4;
      v8 += -16 * ((unsigned int)v8 >> 4);
      do
      {
        v10 = *v3;
        v3 += 16;
        v11 = v10 + v4;
        v12 = v11 + v5;
        v13 = *(v3 - 15) + v11;
        v14 = v13 + v12;
        v15 = *(v3 - 14) + v13;
        v16 = v15 + v14;
        v17 = *(v3 - 13) + v15;
        v18 = v17 + v16;
        v19 = *(v3 - 12) + v17;
        v20 = v19 + v18;
        v21 = *(v3 - 11) + v19;
        v22 = v21 + v20;
        v23 = *(v3 - 10) + v21;
        v24 = v23 + v22;
        v25 = *(v3 - 9) + v23;
        v26 = v25 + v24;
        v27 = *(v3 - 8) + v25;
        v28 = v27 + v26;
        v29 = *(v3 - 7) + v27;
        v30 = v29 + v28;
        v31 = *(v3 - 6) + v29;
        v32 = v31 + v30;
        v33 = *(v3 - 5) + v31;
        v34 = v33 + v32;
        v35 = *(v3 - 4) + v33;
        v36 = v35 + v34;
        v37 = *(v3 - 3) + v35;
        v38 = v37 + v36;
        v39 = *(v3 - 2) + v37;
        v40 = v39 + v38;
        v4 = *(v3 - 1) + v39;
        v5 = v4 + v40;
        --v9;
      }
      while ( v9 );
    }
    for ( ; v8; --v8 )
    {
      v4 += *v3++;
      v5 += v4;
    }
    v4 %= 0xFFF1u;
  }
  return v4 | (v5 << 16);
}

/* ===== sub_6200E3F0 ===== */
/* 6200E3F0..6200E499  169 B */
int __cdecl sub_6200E3F0(int a1, _DWORD *a2, int a3, int a4, int a5)
{
  int result; // eax
  int v6; // esi
  _DWORD v7[14]; // [esp+8h] [ebp-38h] BYREF

  v7[1] = a4;
  v7[3] = a1;
  v7[0] = a3;
  v7[4] = *a2;
  memset(&v7[8], 0, 12);
  result = sub_6200E610(v7, a5, a113, 56);
  if ( !result )
  {
    v6 = sub_6200EA90(v7, 4);
    if ( v6 == 1 )
    {
      *a2 = v7[5];
      return sub_6200EDF0(v7);
    }
    else
    {
      sub_6200EDF0(v7);
      result = -5;
      if ( v6 )
        return v6;
    }
  }
  return result;
}

/* ===== sub_6200E4C0 ===== */
/* 6200E4C0..6200E4C6  6 B */
int *sub_6200E4C0()
{
  return &dword_62026370;
}

/* ===== sub_6200E4D0 ===== */
/* 6200E4D0..6200E605  309 B */
int __cdecl sub_6200E4D0(int a1, unsigned __int8 *a2, unsigned int a3)
{
  unsigned __int8 *v3; // ecx
  unsigned int v5; // esi
  unsigned int v6; // eax
  unsigned int v7; // edi
  unsigned int v8; // eax
  unsigned __int8 *v9; // ecx
  int v10; // ebx
  unsigned int v11; // edx
  int v12; // eax
  int v13; // ebx
  unsigned int v14; // eax
  int v15; // edx
  int v16; // ebx
  unsigned int v17; // edx
  int v18; // eax
  int v19; // ebx
  unsigned int v20; // eax
  int v21; // edx
  int v22; // ebx
  unsigned int v23; // edx
  unsigned int v24; // eax

  v3 = a2;
  if ( !a2 )
    return 0;
  v5 = a3;
  v6 = ~a1;
  if ( a3 >= 8 )
  {
    v7 = a3 >> 3;
    do
    {
      v5 -= 8;
      v8 = (v6 >> 8) ^ dword_62026370[*v3 ^ (unsigned __int8)v6];
      v9 = v3 + 1;
      v10 = v9[1];
      v11 = (v8 >> 8) ^ dword_62026370[*v9++ ^ (unsigned __int8)v8];
      v12 = v10 ^ (unsigned __int8)v11;
      v13 = v9[1];
      v14 = (v11 >> 8) ^ dword_62026370[v12];
      ++v9;
      v15 = v13 ^ (unsigned __int8)v14;
      v16 = v9[1];
      v17 = (v14 >> 8) ^ dword_62026370[v15];
      ++v9;
      v18 = v16 ^ (unsigned __int8)v17;
      v19 = v9[1];
      v20 = (v17 >> 8) ^ dword_62026370[v18];
      ++v9;
      v21 = v19 ^ (unsigned __int8)v20;
      v22 = v9[1];
      v23 = (v20 >> 8) ^ dword_62026370[v21];
      ++v9;
      v24 = (v23 >> 8) ^ dword_62026370[v22 ^ (unsigned __int8)v23];
      v6 = dword_62026370[v9[1] ^ (unsigned __int8)v24] ^ (v24 >> 8);
      v3 = v9 + 2;
      --v7;
    }
    while ( v7 );
  }
  for ( ; v5; --v5 )
    v6 = dword_62026370[*v3++ ^ (unsigned __int8)v6] ^ (v6 >> 8);
  return ~v6;
}

/* ===== sub_6200E610 ===== */
/* 6200E610..6200E635  37 B */
int __cdecl sub_6200E610(int a1, int a2, int a3, int a4)
{
  return sub_6200E640(a1, a2, 8, 15, 8, 0, a3, a4);
}

/* ===== sub_6200E640 ===== */
/* 6200E640..6200E839  505 B */
int __cdecl sub_6200E640(_DWORD *a1, int a2, int a3, int a4, int a5, unsigned int a6, _BYTE *a7, int a8)
{
  int v8; // ebp
  int v10; // eax
  unsigned int v11; // ecx
  int v12; // ebx
  _DWORD *v13; // eax
  _DWORD *v14; // esi
  int v15; // eax
  int v16; // eax
  int v17; // edx
  int v18; // eax
  int v19; // ecx
  int v20; // eax
  unsigned int v21; // ecx

  v8 = 0;
  if ( !a7 || *a7 != *off_6202B728 || a8 != 56 )
    return -6;
  if ( !a1 )
    return -2;
  v10 = a1[8];
  a1[6] = 0;
  if ( !v10 )
  {
    a1[8] = sub_620161A0;
    a1[10] = 0;
  }
  if ( !a1[9] )
    a1[9] = sub_620161C0;
  v11 = a2;
  if ( a2 == -1 )
  {
    a2 = 6;
    v11 = 6;
  }
  v12 = a4;
  if ( a4 < 0 )
  {
    v8 = 1;
    v12 = -a4;
  }
  if ( a5 < 1 || a5 > 9 || a3 != 8 || v12 < 8 || v12 > 15 || v11 > 9 || a6 > 2 )
    return -2;
  v13 = (_DWORD *)((int (__cdecl *)(_DWORD, int, int))a1[8])(a1[10], 1, 5816);
  v14 = v13;
  if ( !v13 )
    return -4;
  a1[7] = v13;
  v13[6] = v8;
  v13[10] = v12;
  *v13 = a1;
  v13[18] = a5 + 7;
  v13[9] = 1 << v12;
  v13[11] = (1 << v12) - 1;
  v15 = 1 << (a5 + 7);
  v14[17] = v15;
  v14[19] = v15 - 1;
  v14[20] = (a5 + 9) / 3u;
  v16 = ((int (__cdecl *)(_DWORD, int, int))a1[8])(a1[10], 1 << v12, 2);
  v17 = v14[9];
  v14[12] = v16;
  v18 = ((int (__cdecl *)(_DWORD, int, int))a1[8])(a1[10], v17, 2);
  v19 = v14[17];
  v14[14] = v18;
  v14[15] = ((int (__cdecl *)(_DWORD, int, int))a1[8])(a1[10], v19, 2);
  v14[1445] = 1 << (a5 + 6);
  v20 = ((int (__cdecl *)(_DWORD, int, int))a1[8])(a1[10], 1 << (a5 + 6), 4);
  v21 = v14[1445];
  v14[2] = v20;
  v14[3] = 4 * v21;
  if ( v14[12] && v14[14] && v14[15] && v20 )
  {
    *((_BYTE *)v14 + 29) = 8;
    v14[1447] = v20 + 2 * (v21 >> 1);
    v14[1444] = v20 + 2 * v21 + v21;
    v14[32] = a6;
    v14[31] = a2;
    return sub_6200E940(a1);
  }
  else
  {
    a1[6] = off_6202CD34[0];
    sub_6200EDF0(a1);
    return -4;
  }
}

/* ===== sub_6200E840 ===== */
/* 6200E840..6200E93A  250 B */
int __cdecl sub_6200E840(int a1, unsigned __int8 *a2, unsigned int a3)
{
  unsigned int v3; // ebp
  int v4; // ebx
  unsigned __int8 *v5; // esi
  unsigned int v7; // eax
  unsigned __int8 *v8; // esi
  int v9; // ecx
  int v10; // eax
  unsigned int v11; // edx
  int v12; // edi
  int v13; // eax

  v3 = a3;
  if ( !a1 )
    return -2;
  v4 = *(_DWORD *)(a1 + 28);
  if ( !v4 )
    return -2;
  v5 = a2;
  if ( !a2 || *(_DWORD *)(v4 + 4) != 42 )
    return -2;
  *(_DWORD *)(a1 + 48) = sub_6200E2C0(*(_DWORD *)(a1 + 48), a2, a3);
  if ( a3 < 3 )
    return 0;
  v7 = *(_DWORD *)(v4 + 36) - 262;
  if ( a3 > v7 )
  {
    v3 = *(_DWORD *)(v4 + 36) - 262;
    v5 = &a2[a3 - v7];
  }
  qmemcpy(*(void **)(v4 + 48), v5, v3);
  v8 = *(unsigned __int8 **)(v4 + 48);
  v9 = *(_DWORD *)(v4 + 80);
  *(_DWORD *)(v4 + 100) = v3;
  *(_DWORD *)(v4 + 84) = v3;
  v10 = *v8;
  *(_DWORD *)(v4 + 64) = v10;
  v11 = 0;
  *(_DWORD *)(v4 + 64) = *(_DWORD *)(v4 + 76) & (v8[1] ^ (v10 << v9));
  do
  {
    v12 = *(_DWORD *)(v4 + 60);
    v13 = *(_DWORD *)(v4 + 76)
        & ((*(_DWORD *)(v4 + 64) << *(_DWORD *)(v4 + 80))
         ^ *(unsigned __int8 *)(*(_DWORD *)(v4 + 48) + v11 + 2));
    *(_DWORD *)(v4 + 64) = v13;
    *(_WORD *)(*(_DWORD *)(v4 + 56) + 2 * (*(_DWORD *)(v4 + 44) & v11)) = *(_WORD *)(v12 + 2 * v13);
    *(_WORD *)(*(_DWORD *)(v4 + 60) + 2 * *(_DWORD *)(v4 + 64)) = v11++;
  }
  while ( v11 <= v3 - 3 );
  return 0;
}

/* ===== sub_6200E940 ===== */
/* 6200E940..6200E9B3  115 B */
int __cdecl sub_6200E940(_DWORD *a1)
{
  _DWORD *v1; // esi
  int v2; // edx

  if ( !a1 )
    return -2;
  v1 = (_DWORD *)a1[7];
  if ( !v1 || !a1[8] || !a1[9] )
    return -2;
  a1[5] = 0;
  a1[2] = 0;
  a1[6] = 0;
  a1[11] = 2;
  v2 = v1[2];
  v1[5] = 0;
  v1[4] = v2;
  if ( (int)v1[6] < 0 )
    v1[6] = 0;
  v1[1] = v1[6] != 0 ? 113 : 42;
  a1[12] = 1;
  v1[8] = 0;
  sub_62013A00(v1);
  sub_6200F050(v1);
  return 0;
}

/* ===== sub_6200E9C0 ===== */
/* 6200E9C0..6200EA8A  202 B */
int __cdecl sub_6200E9C0(int a1, unsigned int a2, unsigned int a3)
{
  int result; // eax
  _DWORD *v4; // edi
  int v5; // ebx

  result = 0;
  if ( !a1 )
    return -2;
  v4 = *(_DWORD **)(a1 + 28);
  if ( !v4 )
    return -2;
  v5 = a2;
  if ( a2 == -1 )
  {
    v5 = 6;
  }
  else if ( a2 > 9 )
  {
    return -2;
  }
  if ( a3 > 2 )
    return -2;
  if ( *(&funcs_6200EC24 + 3 * v4[31]) != *(&funcs_6200EC24 + 3 * v5) && *(_DWORD *)(a1 + 8) )
    result = sub_6200EA90(a1, 1);
  if ( v4[31] != v5 )
  {
    v4[31] = v5;
    v4[30] = (unsigned __int16)word_620267AA[6 * v5];
    v4[33] = (unsigned __int16)word_620267A8[6 * v5];
    v4[34] = (unsigned __int16)word_620267AC[6 * v5];
    v4[29] = (unsigned __int16)word_620267AE[6 * v5];
  }
  v4[32] = a3;
  return result;
}

/* ===== sub_6200EA90 ===== */
/* 6200EA90..6200ED3D  685 B */
int __cdecl sub_6200EA90(int a1, int a2)
{
  int v3; // esi
  int v4; // eax
  int v6; // ecx
  unsigned int v7; // eax
  unsigned int v8; // ecx
  int v9; // eax
  int v10; // ecx
  int v11; // eax
  int v12; // ecx
  int v13; // [esp+14h] [ebp+4h]

  if ( !a1 )
    return -2;
  v3 = *(_DWORD *)(a1 + 28);
  if ( !v3 || (unsigned int)a2 > 4 )
    return -2;
  if ( !*(_DWORD *)(a1 + 12)
    || !*(_DWORD *)a1 && *(_DWORD *)(a1 + 4)
    || (v4 = *(_DWORD *)(v3 + 4), v4 == 666) && a2 != 4 )
  {
    *(char **)(a1 + 24) = off_6202CD2C[0];
    return -2;
  }
  if ( !*(_DWORD *)(a1 + 16) )
  {
    *(char **)(a1 + 24) = off_6202CD38[0];
    return -5;
  }
  v6 = *(_DWORD *)(v3 + 32);
  *(_DWORD *)v3 = a1;
  v13 = v6;
  *(_DWORD *)(v3 + 32) = a2;
  if ( v4 == 42 )
  {
    v7 = (*(_DWORD *)(v3 + 124) - 1) >> 1;
    if ( v7 > 3 )
      v7 = 3;
    v8 = (v7 << 6) | ((*(_DWORD *)(v3 + 40) << 12) - 30720);
    if ( *(_DWORD *)(v3 + 100) )
      v8 |= 0x20u;
    *(_DWORD *)(v3 + 4) = 113;
    sub_6200ED40(v3, v8 - v8 % 0x1F + 31);
    if ( *(_DWORD *)(v3 + 100) )
    {
      sub_6200ED40(v3, HIWORD(*(_DWORD *)(a1 + 48)));
      sub_6200ED40(v3, (unsigned __int16)*(_DWORD *)(a1 + 48));
    }
    *(_DWORD *)(a1 + 48) = 1;
  }
  if ( *(_DWORD *)(v3 + 20) )
  {
    sub_6200ED70(a1);
    if ( !*(_DWORD *)(a1 + 16) )
    {
      *(_DWORD *)(v3 + 32) = -1;
      return 0;
    }
  }
  else if ( !*(_DWORD *)(a1 + 4) && a2 <= v13 && a2 != 4 )
  {
    *(char **)(a1 + 24) = off_6202CD38[0];
    return -5;
  }
  v9 = *(_DWORD *)(v3 + 4);
  v10 = *(_DWORD *)(a1 + 4);
  if ( v9 == 666 )
  {
    if ( v10 )
    {
      *(char **)(a1 + 24) = off_6202CD38[0];
      return -5;
    }
  }
  else if ( v10 )
  {
    goto LABEL_33;
  }
  if ( !*(_DWORD *)(v3 + 108) && (!a2 || v9 == 666) )
  {
LABEL_45:
    if ( a2 != 4 )
      return 0;
    if ( *(_DWORD *)(v3 + 24) )
      return 1;
    sub_6200ED40(v3, HIWORD(*(_DWORD *)(a1 + 48)));
    sub_6200ED40(v3, (unsigned __int16)*(_DWORD *)(a1 + 48));
    sub_6200ED70(a1);
    v12 = *(_DWORD *)(v3 + 20);
    *(_DWORD *)(v3 + 24) = -1;
    return v12 == 0;
  }
LABEL_33:
  v11 = (*(&funcs_6200EC24 + 3 * *(_DWORD *)(v3 + 124)))(v3, a2);
  if ( v11 == 2 || v11 == 3 )
    *(_DWORD *)(v3 + 4) = 666;
  if ( v11 && v11 != 2 )
  {
    if ( v11 == 1 )
    {
      if ( a2 == 1 )
      {
        sub_62013B90(v3);
      }
      else
      {
        sub_62013AF0(v3, 0, 0, 0);
        if ( a2 == 3 )
        {
          *(_WORD *)(*(_DWORD *)(v3 + 60) + 2 * *(_DWORD *)(v3 + 68) - 2) = 0;
          memset(*(void **)(v3 + 60), 0, 2 * *(_DWORD *)(v3 + 68) - 2);
        }
      }
      sub_6200ED70(a1);
      if ( !*(_DWORD *)(a1 + 16) )
      {
        *(_DWORD *)(v3 + 32) = -1;
        return 0;
      }
    }
    goto LABEL_45;
  }
  if ( !*(_DWORD *)(a1 + 16) )
    *(_DWORD *)(v3 + 32) = -1;
  return 0;
}

/* ===== sub_6200ED40 ===== */
/* 6200ED40..6200ED6F  47 B */
int __cdecl sub_6200ED40(int a1, __int16 a2)
{
  int result; // eax
  int v3; // esi
  int v4; // edx

  result = a1;
  *(_BYTE *)(*(_DWORD *)(a1 + 8) + *(_DWORD *)(a1 + 20)) = HIBYTE(a2);
  v3 = *(_DWORD *)(a1 + 8);
  v4 = *(_DWORD *)(a1 + 20) + 1;
  *(_DWORD *)(a1 + 20) = v4;
  *(_BYTE *)(v3 + v4) = a2;
  ++*(_DWORD *)(a1 + 20);
  return result;
}

/* ===== sub_6200ED70 ===== */
/* 6200ED70..6200EDE2  114 B */
_DWORD *__cdecl sub_6200ED70(int a1)
{
  _DWORD *result; // eax
  int v2; // esi
  unsigned int v3; // edx
  int v4; // ecx
  int v5; // ecx
  unsigned int v6; // edi

  result = (_DWORD *)a1;
  v2 = *(_DWORD *)(a1 + 28);
  v3 = *(_DWORD *)(v2 + 20);
  if ( v3 > *(_DWORD *)(a1 + 16) )
    v3 = *(_DWORD *)(a1 + 16);
  if ( v3 )
  {
    qmemcpy(*(void **)(a1 + 12), *(const void **)(v2 + 16), v3);
    v4 = *(_DWORD *)(a1 + 28);
    *(_DWORD *)(a1 + 12) += v3;
    *(_DWORD *)(v4 + 16) += v3;
    v5 = *(_DWORD *)(a1 + 28);
    v6 = *(_DWORD *)(a1 + 16) - v3;
    *(_DWORD *)(a1 + 20) += v3;
    *(_DWORD *)(a1 + 16) = v6;
    *(_DWORD *)(v5 + 20) -= v3;
    result = *(_DWORD **)(a1 + 28);
    if ( !result[5] )
      result[4] = result[2];
  }
  return result;
}

/* ===== sub_6200EDF0 ===== */
/* 6200EDF0..6200EE9A  170 B */
char __cdecl sub_6200EDF0(int a1)
{
  int v1; // eax
  int v2; // edi
  int v3; // eax
  int v4; // ecx
  int v5; // edx

  if ( !a1 )
    return -2;
  v1 = *(_DWORD *)(a1 + 28);
  if ( !v1 )
    return -2;
  v2 = *(_DWORD *)(v1 + 4);
  if ( v2 != 42 && v2 != 113 && v2 != 666 )
    return -2;
  v3 = *(_DWORD *)(v1 + 8);
  if ( v3 )
    (*(void (__cdecl **)(_DWORD, int))(a1 + 36))(*(_DWORD *)(a1 + 40), v3);
  v4 = *(_DWORD *)(a1 + 28);
  if ( *(_DWORD *)(v4 + 60) )
    (*(void (__cdecl **)(_DWORD, _DWORD))(a1 + 36))(*(_DWORD *)(a1 + 40), *(_DWORD *)(v4 + 60));
  if ( *(_DWORD *)(*(_DWORD *)(a1 + 28) + 56) )
    (*(void (__cdecl **)(_DWORD, _DWORD))(a1 + 36))(*(_DWORD *)(a1 + 40), *(_DWORD *)(*(_DWORD *)(a1 + 28) + 56));
  v5 = *(_DWORD *)(a1 + 28);
  if ( *(_DWORD *)(v5 + 48) )
    (*(void (__cdecl **)(_DWORD, _DWORD))(a1 + 36))(*(_DWORD *)(a1 + 40), *(_DWORD *)(v5 + 48));
  (*(void (__cdecl **)(_DWORD, _DWORD))(a1 + 36))(*(_DWORD *)(a1 + 40), *(_DWORD *)(a1 + 28));
  *(_DWORD *)(a1 + 28) = 0;
  return v2 != 113 ? 0 : 0xFD;
}

/* ===== sub_6200EEA0 ===== */
/* 6200EEA0..6200F04F  431 B */
int __cdecl sub_6200EEA0(int a1, _DWORD *a2)
{
  int *v3; // eax
  int *v4; // ebx
  int v6; // ecx
  int v7; // eax
  int v8; // edx
  int v9; // eax
  int v10; // ecx
  int v11; // eax
  void *v12; // edi
  int v13; // esi
  int v14; // ecx
  int v15; // [esp+18h] [ebp+8h]

  if ( !a2 )
    return -2;
  if ( !a1 )
    return -2;
  v15 = a2[7];
  if ( !v15 )
    return -2;
  qmemcpy((void *)a1, a2, 0x38u);
  v3 = (int *)(*(int (__cdecl **)(_DWORD, int, int))(a1 + 32))(*(_DWORD *)(a1 + 40), 1, 5816);
  v4 = v3;
  if ( !v3 )
    return -4;
  *(_DWORD *)(a1 + 28) = v3;
  qmemcpy(v3, (const void *)v15, 0x16B8u);
  v6 = v3[9];
  *v3 = a1;
  v3[12] = (*(int (__cdecl **)(_DWORD, int, int))(a1 + 32))(*(_DWORD *)(a1 + 40), v6, 2);
  v7 = (*(int (__cdecl **)(_DWORD, int, int))(a1 + 32))(*(_DWORD *)(a1 + 40), v4[9], 2);
  v8 = v4[17];
  v4[14] = v7;
  v9 = (*(int (__cdecl **)(_DWORD, int, int))(a1 + 32))(*(_DWORD *)(a1 + 40), v8, 2);
  v10 = v4[1445];
  v4[15] = v9;
  v11 = (*(int (__cdecl **)(_DWORD, int, int))(a1 + 32))(*(_DWORD *)(a1 + 40), v10, 4);
  v12 = (void *)v4[12];
  v4[2] = v11;
  if ( v12 && v4[14] && v4[15] && v11 )
  {
    qmemcpy(v12, *(const void **)(v15 + 48), 2 * v4[9]);
    qmemcpy((void *)v4[14], *(const void **)(v15 + 56), 2 * v4[9]);
    qmemcpy((void *)v4[15], *(const void **)(v15 + 60), 2 * v4[17]);
    qmemcpy((void *)v4[2], *(const void **)(v15 + 8), v4[3]);
    v13 = v4[2];
    v4[4] = v13 + *(_DWORD *)(v15 + 16) - *(_DWORD *)(v15 + 8);
    v14 = v13 + 2 * v4[1445] + v4[1445];
    v4[1447] = v11 + 2 * ((unsigned int)v4[1445] >> 1);
    v4[1444] = v14;
    v4[708] = (int)(v4 + 35);
    v4[711] = (int)(v4 + 608);
    v4[714] = (int)(v4 + 669);
    return 0;
  }
  else
  {
    sub_6200EDF0(a1);
    return -4;
  }
}

/* ===== sub_6200F050 ===== */
/* 6200F050..6200F0E3  147 B */
int __cdecl sub_6200F050(int a1)
{
  int v1; // ecx
  int v2; // eax
  int v3; // ecx
  int result; // eax

  v1 = *(_DWORD *)(a1 + 68);
  *(_DWORD *)(a1 + 52) = 2 * *(_DWORD *)(a1 + 36);
  *(_WORD *)(*(_DWORD *)(a1 + 60) + 2 * v1 - 2) = 0;
  memset(*(void **)(a1 + 60), 0, 2 * *(_DWORD *)(a1 + 68) - 2);
  v2 = 6 * *(_DWORD *)(a1 + 124);
  *(_DWORD *)(a1 + 120) = (unsigned __int16)word_620267AA[v2];
  *(_DWORD *)(a1 + 132) = (unsigned __int16)word_620267A8[v2];
  *(_DWORD *)(a1 + 136) = (unsigned __int16)word_620267AC[v2];
  v3 = (unsigned __int16)word_620267AE[v2];
  *(_DWORD *)(a1 + 100) = 0;
  *(_DWORD *)(a1 + 84) = 0;
  *(_DWORD *)(a1 + 108) = 0;
  result = 2;
  *(_DWORD *)(a1 + 96) = 0;
  *(_DWORD *)(a1 + 64) = 0;
  *(_DWORD *)(a1 + 116) = v3;
  *(_DWORD *)(a1 + 112) = 2;
  *(_DWORD *)(a1 + 88) = 2;
  return result;
}

/* ===== sub_6200F0F0 ===== */
/* 6200F0F0..6200F247  343 B */
int __cdecl sub_6200F0F0(int *a1, int a2)
{
  int v2; // ebx
  unsigned int v3; // eax
  int v4; // ecx
  bool v5; // zf
  int v6; // ecx
  unsigned int v7; // edx
  unsigned int v8; // eax
  int v9; // edx
  int v10; // ecx
  unsigned int v11; // edx
  int v12; // eax
  int v13; // ecx
  int v14; // eax
  int v16; // eax
  int v17; // [esp-14h] [ebp-20h]
  int v18; // [esp-14h] [ebp-20h]
  int v19; // [esp-14h] [ebp-20h]

  v2 = 0xFFFF;
  if ( (unsigned int)(a1[3] - 5) < 0xFFFF )
    v2 = a1[3] - 5;
  while ( 1 )
  {
    v3 = a1[27];
    if ( v3 <= 1 )
    {
      sub_6200F250(a1);
      v3 = a1[27];
      if ( !v3 )
        break;
    }
    v4 = a1[25];
    a1[27] = 0;
    v5 = v3 + v4 == 0;
    a1[25] = v3 + v4;
    v6 = a1[21];
    v7 = a1[25];
    v8 = v6 + v2;
    if ( !v5 && v7 < v8
      || ((a1[25] = v8, a1[27] = v7 - v8, v6 < 0) ? (v9 = 0) : (v9 = v6 + a1[12]),
          sub_62013DF0(a1, v9, v2, 0),
          v17 = *a1,
          a1[21] = a1[25],
          sub_6200ED70(v17),
          *(_DWORD *)(*a1 + 16)) )
    {
      v10 = a1[21];
      v11 = a1[25] - v10;
      if ( v11 < a1[9] - 262 )
        continue;
      v12 = v10 < 0 ? 0 : v10 + a1[12];
      sub_62013DF0(a1, v12, v11, 0);
      v18 = *a1;
      a1[21] = a1[25];
      sub_6200ED70(v18);
      if ( *(_DWORD *)(*a1 + 16) )
        continue;
    }
    return 0;
  }
  if ( !a2 )
    return 0;
  v13 = a1[21];
  if ( v13 < 0 )
    v14 = 0;
  else
    v14 = v13 + a1[12];
  sub_62013DF0(a1, v14, a1[25] - v13, a2 == 4);
  v19 = *a1;
  a1[21] = a1[25];
  sub_6200ED70(v19);
  if ( !*(_DWORD *)(*a1 + 16) )
    return a2 != 4 ? 0 : 2;
  v16 = -(a2 != 4);
  LOBYTE(v16) = v16 & 0xFE;
  return v16 + 3;
}

/* ===== sub_6200F250 ===== */
/* 6200F250..6200F372  290 B */
int __cdecl sub_6200F250(int a1)
{
  unsigned int v1; // ebp
  unsigned int v2; // eax
  int v3; // ecx
  int v4; // edx
  int v5; // eax
  unsigned int v6; // ecx
  int v7; // esi
  int v8; // ecx
  _WORD *v9; // ecx
  __int16 v10; // ax
  unsigned int v11; // esi
  _WORD *v12; // ecx
  __int16 v13; // ax
  int result; // eax
  unsigned int v15; // esi
  int v16; // ecx
  unsigned __int8 *v17; // edi
  int v18; // eax

  v1 = *(_DWORD *)(a1 + 36);
  do
  {
    v2 = *(_DWORD *)(a1 + 100);
    v3 = *(_DWORD *)(a1 + 108);
    v4 = *(_DWORD *)(a1 + 52) - v2 - v3;
    if ( v4 )
    {
      if ( v4 == -1 )
      {
        v4 = -2;
        goto LABEL_20;
      }
    }
    else if ( !v2 && !v3 )
    {
      v4 = v1;
      goto LABEL_20;
    }
    if ( v2 >= *(_DWORD *)(a1 + 36) + v1 - 262 )
    {
      qmemcpy(*(void **)(a1 + 48), (const void *)(*(_DWORD *)(a1 + 48) + v1), v1);
      v5 = *(_DWORD *)(a1 + 84);
      v6 = *(_DWORD *)(a1 + 100) - v1;
      *(_DWORD *)(a1 + 104) -= v1;
      v7 = *(_DWORD *)(a1 + 68);
      *(_DWORD *)(a1 + 100) = v6;
      v8 = *(_DWORD *)(a1 + 60);
      *(_DWORD *)(a1 + 84) = v5 - v1;
      v9 = (_WORD *)(v8 + 2 * v7);
      do
      {
        if ( (unsigned __int16)*--v9 < v1 )
          v10 = 0;
        else
          v10 = *v9 - v1;
        --v7;
        *v9 = v10;
      }
      while ( v7 );
      v11 = v1;
      v12 = (_WORD *)(*(_DWORD *)(a1 + 56) + 2 * v1);
      do
      {
        if ( (unsigned __int16)*--v12 < v1 )
          v13 = 0;
        else
          v13 = *v12 - v1;
        --v11;
        *v12 = v13;
      }
      while ( v11 );
      v4 += v1;
    }
LABEL_20:
    result = *(_DWORD *)a1;
    if ( !*(_DWORD *)(*(_DWORD *)a1 + 4) )
      break;
    result = sub_6200F380(result, *(_DWORD *)(a1 + 48) + *(_DWORD *)(a1 + 100) + *(_DWORD *)(a1 + 108), v4);
    v15 = result + *(_DWORD *)(a1 + 108);
    *(_DWORD *)(a1 + 108) = v15;
    if ( v15 >= 3 )
    {
      v16 = *(_DWORD *)(a1 + 80);
      v17 = (unsigned __int8 *)(*(_DWORD *)(a1 + 100) + *(_DWORD *)(a1 + 48));
      v18 = *v17;
      *(_DWORD *)(a1 + 64) = v18;
      result = *(_DWORD *)(a1 + 76) & (v17[1] ^ (v18 << v16));
      *(_DWORD *)(a1 + 64) = result;
    }
    if ( v15 >= 0x106 )
      break;
    result = *(_DWORD *)(*(_DWORD *)a1 + 4);
  }
  while ( result );
  return result;
}

/* ===== sub_6200F380 ===== */
/* 6200F380..6200F3F1  113 B */
unsigned int __cdecl sub_6200F380(int a1, void *a2, unsigned int a3)
{
  unsigned int v3; // ebx
  int v5; // eax

  v3 = *(_DWORD *)(a1 + 4);
  if ( v3 > a3 )
    v3 = a3;
  if ( !v3 )
    return 0;
  *(_DWORD *)(a1 + 4) -= v3;
  if ( !*(_DWORD *)(*(_DWORD *)(a1 + 28) + 24) )
    *(_DWORD *)(a1 + 48) = sub_6200E2C0(*(_DWORD *)(a1 + 48), *(unsigned __int8 **)a1, v3);
  qmemcpy(a2, *(const void **)a1, v3);
  v5 = *(_DWORD *)(a1 + 8);
  *(_DWORD *)a1 += v3;
  *(_DWORD *)(a1 + 8) = v3 + v5;
  return v3;
}

/* ===== sub_6200F400 ===== */
/* 6200F400..6200F72D  813 B */
int __cdecl sub_6200F400(int a1, int a2)
{
  int v2; // edi
  unsigned int v3; // eax
  int v4; // edx
  int v5; // ecx
  int v6; // eax
  char v7; // cl
  __int16 v8; // ax
  unsigned __int16 v9; // ax
  int v10; // edx
  int v11; // eax
  unsigned int v12; // eax
  unsigned int v13; // edx
  BOOL v14; // ebp
  unsigned int v15; // ecx
  int v16; // eax
  int v17; // edi
  int v18; // edx
  int v19; // ecx
  int v20; // eax
  int v21; // eax
  unsigned int v22; // ecx
  unsigned __int8 *v23; // edx
  int v24; // ecx
  int v25; // eax
  unsigned __int8 v26; // al
  int v27; // ecx
  int v28; // eax
  int v29; // ecx
  int v30; // eax
  int v32; // eax
  int v33; // [esp-14h] [ebp-24h]
  int v34; // [esp-14h] [ebp-24h]

  v2 = 0;
  while ( 1 )
  {
    v3 = *(_DWORD *)(a1 + 108);
    if ( v3 < 0x106 )
    {
      sub_6200F250(a1);
      v3 = *(_DWORD *)(a1 + 108);
      if ( v3 < 0x106 && !a2 )
        return 0;
      if ( !v3 )
        break;
    }
    if ( v3 >= 3 )
    {
      v4 = *(_DWORD *)(a1 + 100);
      v5 = *(_DWORD *)(a1 + 60);
      v6 = *(_DWORD *)(a1 + 76)
         & (*(unsigned __int8 *)(*(_DWORD *)(a1 + 48) + v4 + 2)
          ^ (*(_DWORD *)(a1 + 64) << *(_DWORD *)(a1 + 80)));
      HIWORD(v2) = 0;
      *(_DWORD *)(a1 + 64) = v6;
      LOWORD(v2) = *(_WORD *)(v5 + 2 * v6);
      *(_WORD *)(*(_DWORD *)(a1 + 56) + 2 * (v4 & *(_DWORD *)(a1 + 44))) = v2;
      *(_WORD *)(*(_DWORD *)(a1 + 60) + 2 * *(_DWORD *)(a1 + 64)) = *(_WORD *)(a1 + 100);
    }
    if ( v2 && *(_DWORD *)(a1 + 100) - v2 <= (unsigned int)(*(_DWORD *)(a1 + 36) - 262) && *(_DWORD *)(a1 + 128) != 2 )
      *(_DWORD *)(a1 + 88) = sub_6200F730(a1, v2);
    if ( *(_DWORD *)(a1 + 88) < 3u )
    {
      v26 = *(_BYTE *)(*(_DWORD *)(a1 + 100) + *(_DWORD *)(a1 + 48));
      *(_WORD *)(*(_DWORD *)(a1 + 5788) + 2 * *(_DWORD *)(a1 + 5784)) = 0;
      *(_BYTE *)(*(_DWORD *)(a1 + 5776) + (*(_DWORD *)(a1 + 5784))++) = v26;
      ++*(_WORD *)(a1 + 4 * v26 + 140);
      v14 = *(_DWORD *)(a1 + 5784) == *(_DWORD *)(a1 + 5780) - 1;
      --*(_DWORD *)(a1 + 108);
    }
    else
    {
      v7 = *(_DWORD *)(a1 + 88);
      v8 = *(_WORD *)(a1 + 100) - *(_WORD *)(a1 + 104);
      *(_WORD *)(*(_DWORD *)(a1 + 5788) + 2 * *(_DWORD *)(a1 + 5784)) = v8;
      v9 = v8 - 1;
      *(_BYTE *)(*(_DWORD *)(a1 + 5776) + (*(_DWORD *)(a1 + 5784))++) = v7 - 3;
      v10 = (unsigned __int8)byte_620272CC[(unsigned __int8)(v7 - 3)];
      ++*(_WORD *)(a1 + 4 * v10 + 1168);
      if ( v9 >= 0x100u )
        v11 = (unsigned __int8)byte_620271CC[v9 >> 7];
      else
        v11 = (unsigned __int8)byte_620270CC[v9];
      ++*(_WORD *)(a1 + 4 * v11 + 2432);
      v12 = *(_DWORD *)(a1 + 88);
      v13 = *(_DWORD *)(a1 + 120);
      v14 = *(_DWORD *)(a1 + 5784) == *(_DWORD *)(a1 + 5780) - 1;
      v15 = *(_DWORD *)(a1 + 108) - v12;
      *(_DWORD *)(a1 + 108) = v15;
      if ( v12 > v13 || v15 < 3 )
      {
        v22 = v12 + *(_DWORD *)(a1 + 100);
        v23 = (unsigned __int8 *)(v22 + *(_DWORD *)(a1 + 48));
        *(_DWORD *)(a1 + 100) = v22;
        v24 = *(_DWORD *)(a1 + 80);
        *(_DWORD *)(a1 + 88) = 0;
        v25 = *v23;
        *(_DWORD *)(a1 + 64) = v25;
        *(_DWORD *)(a1 + 64) = *(_DWORD *)(a1 + 76) & (v23[1] ^ (v25 << v24));
        goto LABEL_24;
      }
      *(_DWORD *)(a1 + 88) = v12 - 1;
      do
      {
        v16 = *(_DWORD *)(a1 + 48);
        v17 = *(_DWORD *)(a1 + 64);
        v18 = *(_DWORD *)(a1 + 100) + 1;
        *(_DWORD *)(a1 + 100) = v18;
        v19 = *(_DWORD *)(a1 + 60);
        v20 = *(_DWORD *)(a1 + 76) & ((v17 << *(_DWORD *)(a1 + 80)) ^ *(unsigned __int8 *)(v18 + v16 + 2));
        HIWORD(v2) = 0;
        *(_DWORD *)(a1 + 64) = v20;
        LOWORD(v2) = *(_WORD *)(v19 + 2 * v20);
        *(_WORD *)(*(_DWORD *)(a1 + 56) + 2 * (*(_DWORD *)(a1 + 44) & v18)) = v2;
        *(_WORD *)(*(_DWORD *)(a1 + 60) + 2 * *(_DWORD *)(a1 + 64)) = *(_WORD *)(a1 + 100);
        v21 = *(_DWORD *)(a1 + 88) - 1;
        *(_DWORD *)(a1 + 88) = v21;
      }
      while ( v21 );
    }
    ++*(_DWORD *)(a1 + 100);
LABEL_24:
    if ( v14 )
    {
      v27 = *(_DWORD *)(a1 + 84);
      v28 = v27 < 0 ? 0 : *(_DWORD *)(a1 + 48) + v27;
      sub_62013DF0(a1, v28, *(_DWORD *)(a1 + 100) - v27, 0);
      v33 = *(_DWORD *)a1;
      *(_DWORD *)(a1 + 84) = *(_DWORD *)(a1 + 100);
      sub_6200ED70(v33);
      if ( !*(_DWORD *)(*(_DWORD *)a1 + 16) )
        return 0;
    }
  }
  v29 = *(_DWORD *)(a1 + 84);
  if ( v29 < 0 )
    v30 = 0;
  else
    v30 = v29 + *(_DWORD *)(a1 + 48);
  sub_62013DF0(a1, v30, *(_DWORD *)(a1 + 100) - v29, a2 == 4);
  v34 = *(_DWORD *)a1;
  *(_DWORD *)(a1 + 84) = *(_DWORD *)(a1 + 100);
  sub_6200ED70(v34);
  if ( !*(_DWORD *)(*(_DWORD *)a1 + 16) )
    return a2 != 4 ? 0 : 2;
  v32 = -(a2 != 4);
  LOBYTE(v32) = v32 & 0xFE;
  return v32 + 3;
}

/* ===== sub_6200F730 ===== */
/* 6200F730..6200F89F  367 B */
unsigned int __cdecl sub_6200F730(_DWORD *a1, int a2)
{
  int v3; // esi
  unsigned int v4; // edx
  unsigned int v5; // ebp
  unsigned int v6; // eax
  _BYTE *v7; // ecx
  _BYTE *v8; // ebx
  _BYTE *v10; // edx
  char v11; // al
  _BYTE *v12; // edx
  _BYTE *v13; // ecx
  _BYTE *v14; // edx
  char v15; // al
  _BYTE *v16; // edx
  char v17; // al
  _BYTE *v18; // edx
  char v19; // al
  _BYTE *v20; // edx
  char v21; // al
  _BYTE *v22; // edx
  char v23; // al
  _BYTE *v24; // edx
  char v25; // al
  _BYTE *v26; // edx
  char v27; // al
  _BYTE *v28; // edx
  char v29; // al
  _BYTE *v30; // edx
  int v31; // edx
  unsigned int result; // eax
  char v33; // [esp+13h] [ebp-11h]
  unsigned int v34; // [esp+14h] [ebp-10h]
  int v35; // [esp+18h] [ebp-Ch]
  unsigned int v36; // [esp+1Ch] [ebp-8h]
  unsigned int v37; // [esp+20h] [ebp-4h]
  char v38; // [esp+28h] [ebp+4h]

  v3 = a1[9];
  v4 = a1[25];
  v5 = a1[28];
  v34 = a1[29];
  v6 = a1[34];
  v7 = (_BYTE *)(v4 + a1[12]);
  v35 = v6;
  if ( v4 <= v3 - 262 )
    v36 = 0;
  else
    v36 = v4 - v3 + 262;
  v8 = v7 + 258;
  v38 = v7[v5 - 1];
  v33 = v7[v5];
  if ( v5 >= a1[33] )
    v34 >>= 2;
  v37 = a1[27];
  if ( v6 > v37 )
    v35 = a1[27];
  do
  {
    v10 = (_BYTE *)(a2 + a1[12]);
    if ( v10[v5] == v33 && v10[v5 - 1] == v38 && *v10 == *v7 )
    {
      v11 = v10[1];
      v12 = v10 + 1;
      if ( v11 == v7[1] )
      {
        v13 = v7 + 2;
        v14 = v12 + 1;
        do
        {
          v15 = *++v13;
          v16 = v14 + 1;
          if ( v15 != *v16 )
            break;
          v17 = *++v13;
          v18 = v16 + 1;
          if ( v17 != *v18 )
            break;
          v19 = *++v13;
          v20 = v18 + 1;
          if ( v19 != *v20 )
            break;
          v21 = *++v13;
          v22 = v20 + 1;
          if ( v21 != *v22 )
            break;
          v23 = *++v13;
          v24 = v22 + 1;
          if ( v23 != *v24 )
            break;
          v25 = *++v13;
          v26 = v24 + 1;
          if ( v25 != *v26 )
            break;
          v27 = *++v13;
          v28 = v26 + 1;
          if ( v27 != *v28 )
            break;
          v29 = *++v13;
          v14 = v28 + 1;
          if ( v29 != *v14 )
            break;
        }
        while ( v13 < v8 );
        v30 = v13;
        v7 = v8 - 258;
        v31 = v30 - v8 + 258;
        if ( v31 > (int)v5 )
        {
          a1[26] = a2;
          v5 = v31;
          if ( v31 >= v35 )
            break;
          v38 = v7[v31 - 1];
          v33 = v7[v31];
        }
      }
    }
    a2 = *(unsigned __int16 *)(a1[14] + 2 * (a2 & a1[11]));
    if ( (unsigned __int16)a2 <= v36 )
      break;
    --v34;
  }
  while ( v34 );
  result = v37;
  if ( v5 <= v37 )
    return v5;
  return result;
}

/* ===== sub_6200F8A0 ===== */
/* 6200F8A0..6200FCCA  1066 B */
int __cdecl sub_6200F8A0(_DWORD *a1, int a2)
{
  int v3; // edi
  unsigned int v4; // eax
  int v6; // edx
  int v7; // ecx
  int v8; // eax
  unsigned int v9; // edx
  int v10; // eax
  unsigned int v11; // eax
  unsigned int v12; // eax
  unsigned int v13; // ebp
  __int16 v14; // ax
  unsigned __int16 v15; // ax
  int v16; // eax
  int v17; // eax
  BOOL v18; // ebx
  unsigned int v19; // edx
  int v20; // ecx
  int v21; // eax
  int v22; // eax
  int v23; // ecx
  int v24; // edx
  int v25; // eax
  unsigned __int8 v26; // al
  int v27; // ecx
  int v28; // eax
  int v29; // ecx
  int v30; // edx
  int v31; // ecx
  int v32; // eax
  int v33; // ecx
  int v34; // eax
  int v36; // eax
  int v37; // [esp-14h] [ebp-28h]
  int v38; // [esp-14h] [ebp-28h]
  int v39; // [esp-14h] [ebp-28h]
  unsigned __int8 v40; // [esp+18h] [ebp+4h]
  unsigned __int8 v41; // [esp+1Ch] [ebp+8h]

  v3 = 0;
  while ( 1 )
  {
    v4 = a1[27];
    if ( v4 < 0x106 )
    {
      sub_6200F250((int)a1);
      v4 = a1[27];
      if ( v4 < 0x106 && !a2 )
        return 0;
      if ( !v4 )
        break;
    }
    if ( v4 >= 3 )
    {
      v6 = a1[25];
      v7 = a1[15];
      v8 = a1[19] & (*(unsigned __int8 *)(a1[12] + v6 + 2) ^ (a1[16] << a1[20]));
      HIWORD(v3) = 0;
      a1[16] = v8;
      LOWORD(v3) = *(_WORD *)(v7 + 2 * v8);
      *(_WORD *)(a1[14] + 2 * (v6 & a1[11])) = v3;
      *(_WORD *)(a1[15] + 2 * a1[16]) = *((_WORD *)a1 + 50);
    }
    v9 = a1[22];
    v10 = a1[26];
    a1[28] = v9;
    a1[23] = v10;
    a1[22] = 2;
    if ( v3 && v9 < a1[30] && a1[25] - v3 <= (unsigned int)(a1[9] - 262) )
    {
      if ( a1[32] != 2 )
        a1[22] = sub_6200F730(a1, v3);
      v11 = a1[22];
      if ( v11 <= 5 && (a1[32] == 1 || v11 == 3 && (unsigned int)(a1[25] - a1[26]) > 0x1000) )
        a1[22] = 2;
    }
    v12 = a1[28];
    if ( v12 < 3 || a1[22] > v12 )
    {
      if ( a1[24] )
      {
        v26 = *(_BYTE *)(a1[25] + a1[12] - 1);
        *(_WORD *)(a1[1447] + 2 * a1[1446]) = 0;
        *(_BYTE *)(a1[1444] + a1[1446]++) = v26;
        ++LOWORD(a1[v26 + 35]);
        if ( a1[1446] == a1[1445] - 1 )
        {
          v27 = a1[21];
          if ( v27 < 0 )
            v28 = 0;
          else
            v28 = a1[12] + v27;
          sub_62013DF0(a1, v28, a1[25] - v27, 0);
          v38 = *a1;
          a1[21] = a1[25];
          sub_6200ED70(v38);
        }
        v29 = a1[27] - 1;
        ++a1[25];
        v30 = *a1;
        a1[27] = v29;
        if ( !*(_DWORD *)(v30 + 16) )
          return 0;
      }
      else
      {
        v31 = a1[25] + 1;
        v32 = a1[27] - 1;
        a1[24] = 1;
        a1[25] = v31;
        a1[27] = v32;
      }
    }
    else
    {
      v13 = a1[25] + a1[27] - 3;
      v14 = a1[25] - *((_WORD *)a1 + 46) - 1;
      v40 = *((_BYTE *)a1 + 112) - 3;
      *(_WORD *)(a1[1447] + 2 * a1[1446]) = v14;
      v15 = v14 - 1;
      *(_BYTE *)(a1[1444] + a1[1446]++) = v40;
      ++LOWORD(a1[(unsigned __int8)byte_620272CC[v40] + 292]);
      if ( v15 >= 0x100u )
        v16 = (unsigned __int8)byte_620271CC[v15 >> 7];
      else
        v16 = (unsigned __int8)byte_620270CC[v15];
      ++LOWORD(a1[v16 + 608]);
      v17 = a1[28];
      v18 = a1[1446] == a1[1445] - 1;
      a1[27] += 1 - v17;
      a1[28] = v17 - 2;
      do
      {
        v19 = a1[25] + 1;
        a1[25] = v19;
        if ( v19 <= v13 )
        {
          v20 = a1[15];
          v21 = a1[19] & (*(unsigned __int8 *)(a1[12] + v19 + 2) ^ (a1[16] << a1[20]));
          HIWORD(v3) = 0;
          a1[16] = v21;
          LOWORD(v3) = *(_WORD *)(v20 + 2 * v21);
          *(_WORD *)(a1[14] + 2 * (v19 & a1[11])) = v3;
          *(_WORD *)(a1[15] + 2 * a1[16]) = *((_WORD *)a1 + 50);
        }
        v22 = a1[28] - 1;
        a1[28] = v22;
      }
      while ( v22 );
      v23 = a1[25] + 1;
      a1[24] = 0;
      a1[22] = 2;
      a1[25] = v23;
      if ( v18 )
      {
        v24 = a1[21];
        v25 = v24 < 0 ? 0 : v24 + a1[12];
        sub_62013DF0(a1, v25, v23 - v24, 0);
        v37 = *a1;
        a1[21] = a1[25];
        sub_6200ED70(v37);
        if ( !*(_DWORD *)(*a1 + 16) )
          return 0;
      }
    }
  }
  if ( a1[24] )
  {
    v41 = *(_BYTE *)(a1[25] + a1[12] - 1);
    *(_WORD *)(a1[1447] + 2 * a1[1446]) = 0;
    *(_BYTE *)(a1[1444] + a1[1446]++) = v41;
    ++LOWORD(a1[v41 + 35]);
    a1[24] = 0;
  }
  v33 = a1[21];
  if ( v33 < 0 )
    v34 = 0;
  else
    v34 = v33 + a1[12];
  sub_62013DF0(a1, v34, a1[25] - v33, a2 == 4);
  v39 = *a1;
  a1[21] = a1[25];
  sub_6200ED70(v39);
  if ( !*(_DWORD *)(*a1 + 16) )
    return a2 != 4 ? 0 : 2;
  v36 = -(a2 != 4);
  LOBYTE(v36) = v36 & 0xFE;
  return v36 + 3;
}

/* ===== sub_6200FCF0 ===== */
/* 6200FCF0..6200FF0B  539 B */
_DWORD *__cdecl sub_6200FCF0(char *FileName, char *a2, int FileHandle)
{
  char *v4; // ebx
  _DWORD *v5; // eax
  _DWORD *v6; // ebp
  char *v7; // edx
  char v8; // al
  char v9; // al
  int v10; // esi
  void *v11; // eax
  void *v13; // eax
  FILE *v14; // eax
  unsigned int v15; // [esp+10h] [ebp-58h]
  int v16; // [esp+14h] [ebp-54h]
  char Mode[80]; // [esp+18h] [ebp-50h] BYREF
  _UNKNOWN *retaddr; // [esp+68h] [ebp+0h] BYREF
  char *v19; // [esp+70h] [ebp+8h]

  v16 = -1;
  v15 = 0;
  v4 = a2;
  v19 = Mode;
  if ( !FileName )
    return 0;
  if ( !a2 )
    return 0;
  v5 = malloc(0x64u);
  v6 = v5;
  if ( !v5 )
    return 0;
  v5[8] = 0;
  v5[9] = 0;
  v5[10] = 0;
  v5[17] = 0;
  *v5 = 0;
  v5[18] = 0;
  v5[3] = 0;
  v5[4] = 0;
  v5[1] = 0;
  v5[16] = 0;
  v5[14] = 0;
  v5[15] = 0;
  v5[19] = sub_6200E4D0(0, 0, 0);
  v6[20] = 0;
  v6[22] = 0;
  v7 = (char *)malloc(strlen(FileName) + 1);
  v6[21] = v7;
  if ( !v7 )
    goto LABEL_25;
  strcpy(v7, FileName);
  *((_BYTE *)v6 + 92) = 0;
  do
  {
    if ( *v4 == 114 )
      *((_BYTE *)v6 + 92) = 114;
    if ( *v4 == 119 || *v4 == 97 )
      *((_BYTE *)v6 + 92) = 119;
    v8 = *v4;
    if ( *v4 < 48 || v8 > 57 )
    {
      if ( v8 == 102 )
      {
        v15 = 1;
      }
      else if ( v8 == 104 )
      {
        v15 = 2;
      }
      else
      {
        *v19++ = v8;
      }
    }
    else
    {
      v16 = v8 - 48;
    }
    ++v4;
  }
  while ( v8 && v19 != (char *)&retaddr );
  v9 = *((_BYTE *)v6 + 92);
  if ( !v9 )
  {
LABEL_25:
    sub_62010210(v6);
    return 0;
  }
  if ( v9 == 119 )
  {
    v10 = sub_6200E640(v6, v16, 8, -15, 8, v15, a113, 56);
    v11 = malloc(0x4000u);
    v6[18] = v11;
    v6[3] = v11;
    if ( v10 || !v11 )
      goto LABEL_25;
  }
  else
  {
    v13 = malloc(0x4000u);
    v6[17] = v13;
    *v6 = v13;
    if ( sub_62012890(v6, -15, a113, 56) || !v6[17] )
      goto LABEL_25;
  }
  v6[4] = 0x4000;
  *_errno() = 0;
  if ( FileHandle >= 0 )
    v14 = _fdopen(FileHandle, Mode);
  else
    v14 = fopen(FileName, Mode);
  v6[16] = v14;
  if ( !v14 )
    goto LABEL_25;
  if ( *((_BYTE *)v6 + 92) == 119 )
    v6[24] = 0;
  else
    v6[24] = ftell(v14);
  return v6;
}

/* ===== sub_6200FF10 ===== */
/* 6200FF10..6200FF4B  59 B */
_DWORD *__cdecl sub_6200FF10(int FileHandle, char *a2)
{
  char Buffer[20]; // [esp+4h] [ebp-14h] BYREF

  if ( FileHandle < 0 )
    return 0;
  sprintf(Buffer, "<fd:%d>", FileHandle);
  return sub_6200FCF0(Buffer, a2, FileHandle);
}

/* ===== sub_6200FF50 ===== */
/* 6200FF50..62010196  582 B */
_DWORD *__cdecl sub_6200FF50(FILE *Stream, char *a2)
{
  char *v3; // ebx
  _DWORD *v4; // eax
  _DWORD *v5; // ebp
  char *v6; // edx
  char v7; // al
  char v8; // al
  int v9; // esi
  void *v10; // eax
  void *v12; // eax
  char v13; // cl
  int v14; // [esp+0h] [ebp-7Ch] BYREF
  unsigned int v15; // [esp+10h] [ebp-6Ch]
  int v16; // [esp+14h] [ebp-68h]
  char v17[20]; // [esp+18h] [ebp-64h] BYREF
  char v18; // [esp+2Ch] [ebp-50h] BYREF
  _UNKNOWN *retaddr; // [esp+7Ch] [ebp+0h] BYREF
  char *v20; // [esp+84h] [ebp+8h]

  v20 = &v18;
  strcpy(v17, "debug string ouou");
  v16 = -1;
  v15 = 0;
  v3 = a2;
  if ( !Stream )
    return 0;
  if ( &v14 == (int *)-24 )
    return 0;
  if ( !a2 )
    return 0;
  v4 = malloc(0x64u);
  v5 = v4;
  if ( !v4 )
    return 0;
  v4[8] = 0;
  v4[9] = 0;
  v4[10] = 0;
  v4[17] = 0;
  *v4 = 0;
  v4[18] = 0;
  v4[3] = 0;
  v4[4] = 0;
  v4[1] = 0;
  v4[16] = 0;
  v4[14] = 0;
  v4[15] = 0;
  v4[19] = sub_6200E4D0(0, 0, 0);
  v5[20] = 0;
  v5[22] = 0;
  v6 = (char *)malloc(strlen(v17) + 1);
  v5[21] = v6;
  if ( !v6 )
    goto LABEL_26;
  strcpy(v6, v17);
  *((_BYTE *)v5 + 92) = 0;
  do
  {
    if ( *v3 == 114 )
      *((_BYTE *)v5 + 92) = 114;
    if ( *v3 == 119 || *v3 == 97 )
      *((_BYTE *)v5 + 92) = 119;
    v7 = *v3;
    if ( *v3 < 48 || v7 > 57 )
    {
      if ( v7 == 102 )
      {
        v15 = 1;
      }
      else if ( v7 == 104 )
      {
        v15 = 2;
      }
      else
      {
        *v20++ = v7;
      }
    }
    else
    {
      v16 = v7 - 48;
    }
    ++v3;
  }
  while ( v7 && v20 != (char *)&retaddr );
  v8 = *((_BYTE *)v5 + 92);
  if ( !v8 )
  {
LABEL_26:
    sub_62010210(v5);
    return 0;
  }
  if ( v8 == 119 )
  {
    v9 = sub_6200E640(v5, v16, 8, -15, 8, v15, a113, 56);
    v10 = malloc(0x4000u);
    v5[18] = v10;
    v5[3] = v10;
    if ( v9 || !v10 )
      goto LABEL_26;
  }
  else
  {
    v12 = malloc(0x4000u);
    v5[17] = v12;
    *v5 = v12;
    if ( sub_62012890(v5, -15, a113, 56) || !v5[17] )
      goto LABEL_26;
  }
  v5[4] = 0x4000;
  *_errno() = 0;
  v13 = *((_BYTE *)v5 + 92);
  v5[16] = Stream;
  if ( v13 == 119 )
    v5[24] = 0;
  else
    v5[24] = ftell(Stream);
  return v5;
}

/* ===== sub_62010210 ===== */
/* 62010210..620102C1  177 B */
int __cdecl sub_62010210(LPVOID lpMem)
{
  int v1; // edi
  char v3; // al
  int v4; // eax

  v1 = 0;
  if ( !lpMem )
    return -2;
  if ( *((_DWORD *)lpMem + 20) )
    sub_62017455(*((LPVOID *)lpMem + 20));
  if ( *((_DWORD *)lpMem + 7) )
  {
    v3 = *((_BYTE *)lpMem + 92);
    if ( v3 == 119 )
    {
      LOBYTE(v4) = sub_6200EDF0((int)lpMem);
    }
    else
    {
      if ( v3 != 114 )
        goto LABEL_11;
      v4 = sub_62012840(lpMem);
    }
    v1 = v4;
  }
LABEL_11:
  if ( *((_DWORD *)lpMem + 16) && fclose(*((FILE **)lpMem + 16)) && *_errno() != 29 )
    v1 = -1;
  if ( *((int *)lpMem + 14) < 0 )
    v1 = *((_DWORD *)lpMem + 14);
  if ( *((_DWORD *)lpMem + 17) )
    sub_62017455(*((LPVOID *)lpMem + 17));
  if ( *((_DWORD *)lpMem + 18) )
    sub_62017455(*((LPVOID *)lpMem + 18));
  if ( *((_DWORD *)lpMem + 21) )
    sub_62017455(*((LPVOID *)lpMem + 21));
  sub_62017455(lpMem);
  return v1;
}

/* ===== sub_620102D0 ===== */
/* 620102D0..620104FF  559 B */
int __cdecl sub_620102D0(char **a1, unsigned __int8 *a2, char *a3)
{
  unsigned __int8 *v4; // esi
  char *v5; // eax
  unsigned int v7; // eax
  int v8; // eax
  char *v9; // edx
  char *v10; // eax
  char *v11; // esi
  char *v12; // edi
  char *v13; // esi
  char *v14; // edx
  unsigned int v15; // ecx
  size_t v16; // eax
  int v17; // ebx
  char *v18; // ecx
  int v19; // eax
  char *v20; // ecx
  unsigned __int8 *Buffer; // [esp+10h] [ebp-4h]
  unsigned __int8 *v22; // [esp+18h] [ebp+4h]

  v4 = a2;
  if ( !a1 || *((_BYTE *)a1 + 92) != 114 )
    return -2;
  v5 = a1[14];
  if ( v5 == (char *)-3 || v5 == (char *)-1 )
    return -1;
  if ( v5 == (char *)1 )
    return 0;
  Buffer = a2;
  a1[3] = (char *)a2;
  a1[4] = a3;
  if ( a3 )
  {
    while ( 1 )
    {
      v7 = (unsigned int)a1[1];
      if ( a1[22] )
        break;
      if ( !v7 && !a1[15] )
      {
        *_errno() = 0;
        v8 = sub_62017D20(a1[17], 1u, 0x4000u, (FILE *)a1[16]);
        a1[1] = (char *)v8;
        if ( !v8 )
        {
          v9 = a1[16];
          a1[15] = (char *)1;
          if ( (v9[12] & 0x20) != 0 )
          {
            a1[14] = (char *)-1;
            goto LABEL_34;
          }
        }
        *a1 = a1[17];
      }
      v10 = (char *)sub_620129C0(a1, 0);
      a1[14] = v10;
      if ( v10 == (char *)1 )
      {
        a1[19] = (char *)sub_6200E4D0((int)a1[19], v4, a1[3] - (char *)v4);
        v22 = (unsigned __int8 *)a1[3];
        if ( (char *)sub_62010BC0(a1) == a1[19] )
        {
          sub_62010BC0(a1);
          sub_62010500(a1);
          if ( !a1[14] )
          {
            v11 = a1[2];
            v12 = a1[5];
            sub_620127F0(a1);
            a1[2] = v11;
            a1[5] = v12;
            a1[19] = (char *)sub_6200E4D0(0, 0, 0);
          }
        }
        else
        {
          a1[14] = (char *)-3;
        }
        v4 = v22;
      }
      if ( a1[14] || a1[15] || !a1[4] )
        goto LABEL_34;
    }
    if ( v7 > (unsigned int)a1[4] )
      v7 = (unsigned int)a1[4];
    if ( v7 )
    {
      qmemcpy(a1[3], *a1, v7);
      v13 = *a1;
      v14 = a1[4];
      Buffer = &a2[v7];
      a1[3] = (char *)&a2[v7];
      v15 = (unsigned int)&a1[1][-v7];
      *a1 = &v13[v7];
      a1[4] = &v14[-v7];
      a1[1] = (char *)v15;
    }
    v16 = (size_t)a1[4];
    if ( v16 )
      a1[4] -= sub_62017D20(Buffer, 1u, v16, (FILE *)a1[16]);
    v17 = a3 - a1[4];
    v18 = &a1[5][v17];
    a1[2] += v17;
    a1[5] = v18;
    if ( !v17 )
      a1[15] = (char *)1;
    return v17;
  }
  else
  {
LABEL_34:
    v19 = sub_6200E4D0((int)a1[19], v4, a1[3] - (char *)v4);
    v20 = a1[4];
    a1[19] = (char *)v19;
    return a3 - v20;
  }
}

/* ===== sub_62010500 ===== */
/* 62010500..6201064C  332 B */
char __cdecl sub_62010500(int *a1)
{
  int v1; // ebx
  int *v2; // edi
  int v3; // eax
  int v4; // edi
  int v5; // eax
  char v6; // bl
  int v7; // edi
  int v8; // edi
  int v9; // ecx
  int v10; // edi
  int i; // eax
  int j; // eax
  int v14; // edi
  int v15; // ecx
  int v16; // eax

  v1 = 0;
  v2 = dword_6202B72C;
  while ( 1 )
  {
    v3 = sub_62010650(a1);
    if ( v3 != *v2 )
      break;
    ++v2;
    ++v1;
    if ( v2 >= (int *)Format )
    {
      v4 = sub_62010650(a1);
      LOBYTE(v5) = sub_62010650(a1);
      v6 = v5;
      if ( v4 != 8 || (v5 & 0xE0) != 0 )
      {
        a1[14] = -3;
      }
      else
      {
        v7 = 6;
        do
        {
          sub_62010650(a1);
          --v7;
        }
        while ( v7 );
        if ( (v6 & 4) != 0 )
        {
          v8 = sub_62010650(a1);
          v9 = (sub_62010650(a1) << 8) + v8;
          v10 = v9 - 1;
          if ( v9 )
          {
            do
            {
              if ( sub_62010650(a1) == -1 )
                break;
            }
            while ( v10-- );
          }
        }
        if ( (v6 & 8) != 0 )
        {
          for ( i = sub_62010650(a1); i; i = sub_62010650(a1) )
          {
            if ( i == -1 )
              break;
          }
        }
        if ( (v6 & 0x10) != 0 )
        {
          for ( j = sub_62010650(a1); j; j = sub_62010650(a1) )
          {
            if ( j == -1 )
              break;
          }
        }
        if ( (v6 & 2) != 0 )
        {
          v14 = 2;
          do
          {
            sub_62010650(a1);
            --v14;
          }
          while ( v14 );
        }
        v5 = -(a1[15] != 0);
        LOBYTE(v5) = v5 & 0xFD;
        a1[14] = v5;
      }
      return v5;
    }
  }
  if ( v1 )
  {
    v15 = *a1 - 1;
    ++a1[1];
    *a1 = v15;
  }
  if ( v3 != -1 )
  {
    v16 = *a1 - 1;
    ++a1[1];
    *a1 = v16;
    a1[22] = 1;
  }
  v5 = a1[1] == 0;
  a1[14] = v5;
  return v5;
}

/* ===== sub_62010650 ===== */
/* 62010650..620106C2  114 B */
int __cdecl sub_62010650(int a1)
{
  int result; // eax
  int v2; // eax
  int v3; // edx

  if ( *(_DWORD *)(a1 + 60) )
    return -1;
  if ( *(_DWORD *)(a1 + 4) )
    goto LABEL_8;
  *_errno() = 0;
  v2 = sub_62017D20(*(void **)(a1 + 68), 1u, 0x4000u, *(FILE **)(a1 + 64));
  *(_DWORD *)(a1 + 4) = v2;
  if ( v2 )
  {
    *(_DWORD *)a1 = *(_DWORD *)(a1 + 68);
LABEL_8:
    --*(_DWORD *)(a1 + 4);
    return *(unsigned __int8 *)(*(_DWORD *)a1)++;
  }
  v3 = *(_DWORD *)(a1 + 64);
  *(_DWORD *)(a1 + 60) = 1;
  result = -1;
  if ( (*(_BYTE *)(v3 + 12) & 0x20) != 0 )
    *(_DWORD *)(a1 + 56) = -1;
  return result;
}

/* ===== sub_62010700 ===== */
/* 62010700..62010754  84 B */
unsigned __int8 *__cdecl sub_62010700(char **a1, unsigned __int8 *a2, int a3)
{
  unsigned __int8 *v3; // esi
  int i; // edi
  char v5; // al

  v3 = a2;
  if ( !a2 || a3 <= 0 )
    return 0;
  for ( i = a3 - 1; i > 0; --i )
  {
    if ( sub_620102D0(a1, v3, (char *)1) != 1 )
      break;
    v5 = *v3++;
    if ( v5 == 10 )
      break;
  }
  *v3 = 0;
  if ( a2 == v3 && i > 0 )
    return 0;
  else
    return a2;
}

/* ===== sub_62010760 ===== */
/* 62010760..620107F6  150 B */
int __cdecl sub_62010760(int a1, unsigned __int8 *a2, unsigned int a3)
{
  int v3; // eax
  int v4; // eax
  int v5; // ecx
  void *v7; // [esp-18h] [ebp-1Ch]
  FILE *v8; // [esp-Ch] [ebp-10h]

  if ( !a1 || *(_BYTE *)(a1 + 92) != 119 )
    return -2;
  *(_DWORD *)a1 = a2;
  *(_DWORD *)(a1 + 4) = a3;
  if ( !a3 )
    goto LABEL_11;
  while ( 1 )
  {
    if ( *(_DWORD *)(a1 + 16) )
      goto LABEL_7;
    v8 = *(FILE **)(a1 + 64);
    v7 = *(void **)(a1 + 72);
    *(_DWORD *)(a1 + 12) = v7;
    if ( sub_62017B6A(v7, 1u, 0x4000u, v8) != 0x4000 )
      break;
    *(_DWORD *)(a1 + 16) = 0x4000;
LABEL_7:
    v3 = sub_6200EA90(a1, 0);
    *(_DWORD *)(a1 + 56) = v3;
    if ( v3 || !*(_DWORD *)(a1 + 4) )
      goto LABEL_11;
  }
  *(_DWORD *)(a1 + 56) = -1;
LABEL_11:
  v4 = sub_6200E4D0(*(_DWORD *)(a1 + 76), a2, a3);
  v5 = *(_DWORD *)(a1 + 4);
  *(_DWORD *)(a1 + 76) = v4;
  return a3 - v5;
}

/* ===== sub_62010900 ===== */
/* 62010900..620109B6  182 B */
int __cdecl sub_62010900(int a1, int a2)
{
  BOOL v2; // ebx
  int v3; // eax
  size_t v4; // edi
  int v5; // edx
  int v6; // eax
  int result; // eax

  v2 = 0;
  if ( !a1 || *(_BYTE *)(a1 + 92) != 119 )
    return -2;
  *(_DWORD *)(a1 + 4) = 0;
  do
  {
    v3 = *(_DWORD *)(a1 + 16);
    v4 = 0x4000 - v3;
    if ( v3 != 0x4000 )
    {
      if ( sub_62017B6A(*(void **)(a1 + 72), 1u, v4, *(FILE **)(a1 + 64)) != v4 )
      {
        result = -1;
        *(_DWORD *)(a1 + 56) = -1;
        return result;
      }
      v5 = *(_DWORD *)(a1 + 72);
      *(_DWORD *)(a1 + 16) = 0x4000;
      *(_DWORD *)(a1 + 12) = v5;
    }
    if ( v2 )
      break;
    v6 = sub_6200EA90(a1, a2);
    *(_DWORD *)(a1 + 56) = v6;
    if ( !v4 && v6 == -5 )
      *(_DWORD *)(a1 + 56) = 0;
    v2 = *(_DWORD *)(a1 + 16) || *(_DWORD *)(a1 + 56) == 1;
  }
  while ( *(_DWORD *)(a1 + 56) <= 1u );
  return *(_DWORD *)(a1 + 56) != 1 ? *(_DWORD *)(a1 + 56) : 0;
}

/* ===== sub_620109C0 ===== */
/* 620109C0..62010B0C  332 B */
int __cdecl sub_620109C0(int a1, int Offset, int a3)
{
  int v3; // eax
  int v4; // ebx
  void *v5; // edi
  unsigned int v6; // eax
  int v7; // eax
  int v9; // edi
  int v10; // ecx
  unsigned int v11; // eax
  int v12; // eax
  int v13; // eax
  FILE *v14; // [esp-Ch] [ebp-18h]

  if ( a1 )
  {
    if ( a3 != 2 )
    {
      v3 = *(_DWORD *)(a1 + 56);
      if ( v3 != -1 && v3 != -3 )
      {
        if ( *(_BYTE *)(a1 + 92) == 119 )
        {
          v4 = Offset;
          if ( !a3 )
            v4 = Offset - *(_DWORD *)(a1 + 8);
          if ( v4 >= 0 )
          {
            if ( !*(_DWORD *)(a1 + 68) )
            {
              v5 = malloc(0x4000u);
              *(_DWORD *)(a1 + 68) = v5;
              memset(v5, 0, 0x4000u);
            }
            if ( v4 <= 0 )
              return *(_DWORD *)(a1 + 8);
            while ( 1 )
            {
              v6 = 0x4000;
              if ( v4 < 0x4000 )
                v6 = v4;
              v7 = sub_62010760(a1, *(unsigned __int8 **)(a1 + 68), v6);
              if ( !v7 )
                break;
              v4 -= v7;
              if ( v4 <= 0 )
                return *(_DWORD *)(a1 + 8);
            }
          }
          return -1;
        }
        v9 = Offset;
        if ( a3 == 1 )
          v9 = *(_DWORD *)(a1 + 20) + Offset;
        if ( v9 >= 0 )
        {
          if ( *(_DWORD *)(a1 + 88) )
          {
            v10 = *(_DWORD *)(a1 + 68);
            v14 = *(FILE **)(a1 + 64);
            *(_DWORD *)(a1 + 4) = 0;
            *(_DWORD *)a1 = v10;
            if ( fseek(v14, v9, 0) >= 0 )
            {
              *(_DWORD *)(a1 + 20) = v9;
              *(_DWORD *)(a1 + 8) = v9;
              return v9;
            }
            return -1;
          }
          v11 = *(_DWORD *)(a1 + 20);
          if ( v9 < v11 )
          {
            if ( (int)sub_62010B10(a1) < 0 )
              return -1;
          }
          else
          {
            v9 -= v11;
          }
          if ( !v9 )
            return *(_DWORD *)(a1 + 20);
          if ( !*(_DWORD *)(a1 + 72) )
            *(_DWORD *)(a1 + 72) = malloc(0x4000u);
          if ( v9 <= 0 )
            return *(_DWORD *)(a1 + 20);
          while ( 1 )
          {
            v12 = 0x4000;
            if ( v9 < 0x4000 )
              v12 = v9;
            v13 = sub_620102D0((char **)a1, *(unsigned __int8 **)(a1 + 72), (char *)v12);
            if ( v13 <= 0 )
              break;
            v9 -= v13;
            if ( v9 <= 0 )
              return *(_DWORD *)(a1 + 20);
          }
        }
      }
    }
  }
  return -1;
}

/* ===== sub_62010B10 ===== */
/* 62010B10..62010B80  112 B */
int __cdecl sub_62010B10(int a1)
{
  int v1; // eax

  if ( !a1 || *(_BYTE *)(a1 + 92) != 114 )
    return -1;
  v1 = *(_DWORD *)(a1 + 68);
  *(_DWORD *)(a1 + 56) = 0;
  *(_DWORD *)(a1 + 60) = 0;
  *(_DWORD *)(a1 + 4) = 0;
  *(_DWORD *)a1 = v1;
  *(_DWORD *)(a1 + 76) = sub_6200E4D0(0, 0, 0);
  if ( *(_DWORD *)(a1 + 96) )
  {
    sub_620127F0(a1);
    return fseek(*(FILE **)(a1 + 64), *(_DWORD *)(a1 + 96), 0);
  }
  else
  {
    rewind(*(FILE **)(a1 + 64));
    return 0;
  }
}

/* ===== sub_62010BC0 ===== */
/* 62010BC0..62010C01  65 B */
int __cdecl sub_62010BC0(int a1)
{
  int v1; // edi
  int v2; // edi
  int v3; // edi
  int v4; // eax

  v1 = sub_62010650(a1);
  v2 = (sub_62010650(a1) << 8) + v1;
  v3 = (sub_62010650(a1) << 16) + v2;
  v4 = sub_62010650(a1);
  if ( v4 == -1 )
    *(_DWORD *)(a1 + 56) = -3;
  return v3 + (v4 << 24);
}

/* ===== sub_62010C10 ===== */
/* 62010C10..62010C5D  77 B */
int __cdecl sub_62010C10(int a1)
{
  if ( !a1 )
    return -2;
  if ( *(_BYTE *)(a1 + 92) == 119 && !sub_62010900(a1, 4) )
  {
    sub_62010C60(*(FILE **)(a1 + 64), *(_DWORD *)(a1 + 76));
    sub_62010C60(*(FILE **)(a1 + 64), *(_DWORD *)(a1 + 8));
  }
  return sub_62010210((LPVOID)a1);
}

/* ===== sub_62010C60 ===== */
/* 62010C60..62010C8B  43 B */
int __cdecl sub_62010C60(FILE *Stream, unsigned int a2)
{
  int v3; // ebx
  int result; // eax

  v3 = 4;
  do
  {
    result = fputc((unsigned __int8)a2, Stream);
    a2 >>= 8;
    --v3;
  }
  while ( v3 );
  return result;
}

/* ===== sub_62010C90 ===== */
/* 62010C90..62010D9B  267 B */
char *__cdecl sub_62010C90(int a1, _DWORD *a2)
{
  int v3; // eax
  char *v4; // ebp
  char *v5; // eax
  const char *v6; // edi

  if ( a1 )
  {
    v3 = *(_DWORD *)(a1 + 56);
    *a2 = v3;
    if ( v3 )
    {
      v4 = Buffer;
      if ( v3 != -1 )
        v4 = *(char **)(a1 + 24);
      if ( !v4 || !*v4 )
        v4 = (char *)*(&off_6202CD24 - *(_DWORD *)(a1 + 56));
      if ( *(_DWORD *)(a1 + 80) )
        sub_62017455(*(LPVOID *)(a1 + 80));
      v5 = (char *)malloc(strlen(v4) + strlen(*(const char **)(a1 + 84)) + 3);
      v6 = *(const char **)(a1 + 84);
      *(_DWORD *)(a1 + 80) = v5;
      strcpy(v5, v6);
      strcat(*(char **)(a1 + 80), (const char *)&dword_6202B750);
      strcat(*(char **)(a1 + 80), v4);
      return *(char **)(a1 + 80);
    }
    else
    {
      return Buffer;
    }
  }
  else
  {
    *a2 = -2;
    return off_6202CD2C[0];
  }
}

/* ===== sub_62010DA0 ===== */
/* 62010DA0..62010E1B  123 B */
int (__cdecl *__cdecl sub_62010DA0(_DWORD *a1, int a2, _DWORD *a3))(_DWORD, _DWORD, _DWORD)
{
  int v3; // eax
  int (__cdecl *result)(_DWORD, _DWORD, _DWORD); // eax

  if ( a3 )
    *a3 = a1[15];
  if ( *a1 == 4 || *a1 == 5 )
    (*(void (__cdecl **)(_DWORD, _DWORD))(a2 + 36))(*(_DWORD *)(a2 + 40), a1[3]);
  if ( *a1 == 6 )
    sub_62012440(a1[1], a2);
  v3 = a1[10];
  *a1 = 0;
  a1[13] = v3;
  a1[12] = v3;
  result = (int (__cdecl *)(_DWORD, _DWORD, _DWORD))a1[14];
  a1[7] = 0;
  a1[8] = 0;
  if ( result )
  {
    result = (int (__cdecl *)(_DWORD, _DWORD, _DWORD))result(0, 0, 0);
    a1[15] = result;
    *(_DWORD *)(a2 + 48) = result;
  }
  return result;
}

/* ===== sub_62010E20 ===== */
/* 62010E20..62010EC0  160 B */
int __cdecl sub_62010E20(int a1, int a2, int a3)
{
  int result; // eax
  _DWORD *v4; // esi
  int v5; // eax
  int v6; // eax

  result = (*(int (__cdecl **)(_DWORD, int, int))(a1 + 32))(*(_DWORD *)(a1 + 40), 1, 64);
  v4 = (_DWORD *)result;
  if ( result )
  {
    v5 = (*(int (__cdecl **)(_DWORD, int, int))(a1 + 32))(*(_DWORD *)(a1 + 40), 8, 1440);
    v4[9] = v5;
    if ( v5 )
    {
      v6 = (*(int (__cdecl **)(_DWORD, int, int))(a1 + 32))(*(_DWORD *)(a1 + 40), 1, a3);
      v4[10] = v6;
      if ( v6 )
      {
        v4[11] = a3 + v6;
        v4[14] = a2;
        *v4 = 0;
        sub_62010DA0(v4, a1, 0);
        return (int)v4;
      }
      else
      {
        (*(void (__cdecl **)(_DWORD, _DWORD))(a1 + 36))(*(_DWORD *)(a1 + 40), v4[9]);
        (*(void (__cdecl **)(_DWORD, _DWORD *))(a1 + 36))(*(_DWORD *)(a1 + 40), v4);
        return 0;
      }
    }
    else
    {
      (*(void (__cdecl **)(_DWORD, _DWORD *))(a1 + 36))(*(_DWORD *)(a1 + 40), v4);
      return 0;
    }
  }
  return result;
}

/* ===== sub_62010EC0 ===== */
/* 62010EC0..62011B7F  3263 B */
int __cdecl sub_62010EC0(_DWORD *a1, unsigned __int8 **a2, int a3)
{
  unsigned int v4; // ebp
  char *v5; // ecx
  unsigned int v6; // eax
  int v7; // eax
  unsigned int v8; // esi
  unsigned __int8 *v9; // eax
  unsigned __int8 *v10; // edi
  int v11; // edx
  unsigned int v12; // ebp
  int v13; // ecx
  int v14; // eax
  unsigned int v15; // esi
  unsigned __int8 *v16; // edi
  unsigned __int8 *v17; // eax
  int v18; // edx
  unsigned int v19; // edi
  unsigned int v20; // ecx
  char *v21; // ecx
  char *v22; // edx
  unsigned int v23; // eax
  unsigned int v24; // esi
  int v25; // eax
  char *v26; // edx
  unsigned int v27; // esi
  unsigned int v28; // eax
  unsigned int v29; // eax
  unsigned int v30; // eax
  unsigned int v31; // ecx
  unsigned int v32; // edi
  unsigned __int8 *v33; // esi
  unsigned __int8 *v34; // eax
  int v35; // edx
  unsigned int v36; // eax
  unsigned int v37; // ecx
  unsigned __int8 **v38; // esi
  int v39; // eax
  unsigned int v40; // edi
  unsigned __int8 *v41; // eax
  char v42; // cl
  int v43; // eax
  unsigned int v44; // edx
  unsigned int v45; // ecx
  unsigned int v46; // eax
  int v47; // edx
  int v48; // ecx
  int v49; // eax
  int v50; // edx
  unsigned int v51; // eax
  int v52; // eax
  int v53; // ecx
  int v54; // eax
  int v55; // eax
  int v56; // edx
  unsigned int v57; // edi
  int v58; // eax
  int v59; // ecx
  unsigned int v60; // eax
  int v61; // eax
  unsigned __int8 *v62; // edi
  unsigned __int8 *v63; // edx
  int v64; // eax
  char *v65; // ecx
  unsigned __int8 *v66; // edi
  unsigned int v67; // eax
  int v68; // eax
  int v69; // ebp
  int result; // eax
  unsigned __int8 *v71; // ebp
  unsigned __int8 *v72; // ebp
  unsigned __int8 *v73; // esi
  unsigned __int8 *v74; // ebp
  int v75; // ebp
  unsigned __int8 *v76; // ebp
  unsigned __int8 *v77; // edx
  unsigned __int8 *v78; // ebp
  unsigned __int8 *v79; // esi
  unsigned __int8 *v80; // esi
  unsigned __int8 *v81; // ebp
  unsigned __int8 *v82; // edi
  unsigned __int8 *v83; // edx
  unsigned __int8 *v84; // esi
  unsigned __int8 *v85; // ebp
  unsigned __int8 *v86; // ecx
  unsigned __int8 *v87; // edx
  bool v88; // zf
  unsigned __int8 *v89; // edi
  unsigned __int8 *v90; // ecx
  unsigned __int8 *v91; // edi
  unsigned __int8 *v92; // ecx
  unsigned __int8 *v93; // edi
  char *v94; // ecx
  unsigned __int8 *v95; // ebp
  unsigned __int8 *v96; // ebp
  unsigned __int8 *v97; // esi
  unsigned __int8 *v98; // ebp
  unsigned __int8 *v99; // esi
  unsigned __int8 *v100; // ebp
  int v101; // [esp-1Ch] [ebp-5Ch]
  int v102; // [esp-14h] [ebp-54h]
  int v103; // [esp-8h] [ebp-48h]
  int v104; // [esp-8h] [ebp-48h]
  unsigned __int8 *v105; // [esp+10h] [ebp-30h]
  unsigned __int8 *v106; // [esp+14h] [ebp-2Ch]
  unsigned int v107; // [esp+18h] [ebp-28h]
  int v108; // [esp+18h] [ebp-28h]
  int v109; // [esp+18h] [ebp-28h]
  int v110; // [esp+18h] [ebp-28h]
  int v111; // [esp+1Ch] [ebp-24h] BYREF
  unsigned int v112; // [esp+20h] [ebp-20h] BYREF
  int v113; // [esp+24h] [ebp-1Ch] BYREF
  int v114; // [esp+28h] [ebp-18h] BYREF
  int v115; // [esp+2Ch] [ebp-14h] BYREF
  int v116; // [esp+30h] [ebp-10h] BYREF
  unsigned int v117; // [esp+34h] [ebp-Ch]
  int v118; // [esp+38h] [ebp-8h] BYREF
  int v119; // [esp+3Ch] [ebp-4h] BYREF
  char *v120; // [esp+44h] [ebp+4h]
  int v121; // [esp+4Ch] [ebp+Ch]

  v4 = a1[7];
  v105 = *a2;
  v5 = (char *)a1[13];
  v107 = a1[8];
  v6 = a1[12];
  v106 = a2[1];
  v120 = v5;
  if ( (unsigned int)v5 >= v6 )
    v7 = a1[11] - (_DWORD)v5;
  else
    v7 = v6 - (_DWORD)v5 - 1;
  v111 = v7;
  while ( 2 )
  {
    switch ( *a1 )
    {
      case 0:
        v8 = v107;
        if ( v4 >= 3 )
        {
          v10 = v105;
LABEL_12:
          a1[6] = v8 & 1;
          switch ( (unsigned __int8)(v8 & 7) >> 1 )
          {
            case 0:
              v12 = v4 - 3;
              *a1 = 1;
              v13 = v12 & 7;
              v4 = v12 - v13;
              v107 = v8 >> 3 >> v13;
              continue;
            case 1:
              sub_62013690(&v116, &v115, &v114, &v113);
              v14 = sub_62011C50(v116, v115, v114, v113, a2);
              a1[1] = v14;
              if ( v14 )
              {
                v107 = v8 >> 3;
                v4 -= 3;
                *a1 = 6;
                continue;
              }
              a1[8] = v8;
              a1[7] = v4;
              v71 = a2[2];
              a2[1] = v106;
              a2[2] = &v71[v10 - *a2];
              *a2 = v10;
              a1[13] = v120;
              result = sub_620136C0(a1, a2, -4);
              break;
            case 2:
              v107 = v8 >> 3;
              v4 -= 3;
              *a1 = 3;
              continue;
            case 3:
              *a1 = 9;
              a2[6] = (unsigned __int8 *)aInvalidBlockTy;
              a1[8] = v8 >> 3;
              a1[7] = v4 - 3;
              v72 = a2[2];
              a2[1] = v106;
              a2[2] = &v72[v10 - *a2];
              *a2 = v10;
              a1[13] = v120;
              return sub_620136C0(a1, a2, -3);
            default:
              continue;
          }
        }
        else
        {
          v9 = v106;
          v10 = v105;
          while ( v9 )
          {
            --v9;
            a3 = 0;
            v11 = *v10 << v4;
            v4 += 8;
            v106 = v9;
            v8 |= v11;
            ++v10;
            v107 = v8;
            v105 = v10;
            if ( v4 >= 3 )
              goto LABEL_12;
          }
          a1[8] = v8;
          a1[7] = v4;
          v69 = (int)&a2[2][v10 - *a2];
          a2[1] = 0;
          a2[2] = (unsigned __int8 *)v69;
          *a2 = v10;
          a1[13] = v120;
          return sub_620136C0(a1, a2, a3);
        }
        return result;
      case 1:
        v15 = v107;
        v16 = v106;
        v17 = v105;
        if ( v4 >= 0x20 )
          goto LABEL_20;
        do
        {
          if ( !v16 )
          {
            a1[8] = v15;
            a1[7] = v4;
            v73 = *a2;
            v74 = a2[2];
            a2[1] = 0;
            *a2 = v17;
            a2[2] = &v74[v17 - v73];
            a1[13] = v120;
            return sub_620136C0(a1, a2, a3);
          }
          a3 = 0;
          --v16;
          v18 = *v17 << v4;
          v4 += 8;
          v106 = v16;
          v15 |= v18;
          v105 = ++v17;
        }
        while ( v4 < 0x20 );
LABEL_20:
        if ( (unsigned __int16)v15 != ~v15 >> 16 )
        {
          *a1 = 9;
          a2[6] = (unsigned __int8 *)aInvalidStoredB;
          a1[8] = v15;
          a1[7] = v4;
          v75 = (int)&a2[2][v17 - *a2];
          *a2 = v17;
          a2[1] = v16;
          a2[2] = (unsigned __int8 *)v75;
          a1[13] = v120;
          return sub_620136C0(a1, a2, -3);
        }
        v4 = 0;
        a1[1] = (unsigned __int16)v15;
        v107 = 0;
        if ( (_WORD)v15 )
        {
          *a1 = 2;
          continue;
        }
LABEL_47:
        *a1 = a1[6] != 0 ? 7 : 0;
        continue;
      case 2:
        v19 = (unsigned int)v106;
        if ( !v106 )
        {
          a1[8] = v107;
          a1[7] = v4;
          v76 = a2[2];
          v77 = (unsigned __int8 *)(v105 - *a2);
          *a2 = v105;
          a2[1] = 0;
          a2[2] = &v76[(_DWORD)v77];
          a1[13] = v120;
          return sub_620136C0(a1, a2, a3);
        }
        v20 = v111;
        if ( v111 )
          goto LABEL_42;
        v21 = (char *)a1[11];
        v22 = v120;
        if ( v120 == v21 )
        {
          v23 = a1[12];
          v24 = a1[10];
          if ( v23 != v24 )
          {
            v22 = (char *)a1[10];
            v120 = v22;
            v20 = v24 >= v23 ? (unsigned int)&v21[-v24] : v23 - v24 - 1;
            v111 = v20;
            if ( v20 )
              goto LABEL_42;
          }
        }
        a1[13] = v22;
        v25 = sub_620136C0(a1, a2, a3);
        v26 = (char *)a1[13];
        v27 = a1[12];
        v121 = v25;
        v120 = v26;
        if ( (unsigned int)v26 >= v27 )
          v20 = a1[11] - (_DWORD)v26;
        else
          v20 = v27 - (_DWORD)v26 - 1;
        v28 = a1[11];
        v111 = v20;
        v112 = v28;
        if ( v26 == (char *)v28 )
        {
          v29 = a1[10];
          if ( v27 != v29 )
          {
            v26 = (char *)a1[10];
            v120 = v26;
            if ( v29 >= v27 )
              v20 = v112 - v29;
            else
              v20 = v27 - v29 - 1;
            v111 = v20;
          }
        }
        if ( !v20 )
        {
          a1[8] = v107;
          a1[7] = v4;
          v78 = *a2;
          v79 = a2[2];
          a2[1] = v106;
          *a2 = v105;
          a2[2] = &v79[v105 - v78];
          a1[13] = v26;
          return sub_620136C0(a1, a2, v121);
        }
        v19 = (unsigned int)v106;
LABEL_42:
        v30 = a1[1];
        a3 = 0;
        if ( v30 > v19 )
          v30 = v19;
        if ( v30 > v20 )
          v30 = v20;
        qmemcpy(v120, v105, v30);
        v105 += v30;
        v31 = a1[1] - v30;
        v106 -= v30;
        v120 += v30;
        v111 -= v30;
        a1[1] = v31;
        if ( !v31 )
          goto LABEL_47;
        continue;
      case 3:
        v32 = v107;
        if ( v4 >= 0xE )
          goto LABEL_52;
        v33 = v106;
        v34 = v105;
        do
        {
          if ( !v33 )
          {
            a1[8] = v32;
            a1[7] = v4;
            v80 = *a2;
            v81 = a2[2];
            *a2 = v105;
            a2[1] = 0;
            a2[2] = &v81[v105 - v80];
            a1[13] = v120;
            return sub_620136C0(a1, a2, a3);
          }
          --v33;
          a3 = 0;
          v35 = *v34 << v4;
          v4 += 8;
          v106 = v33;
          v32 |= v35;
          v105 = ++v34;
        }
        while ( v4 < 0xE );
LABEL_52:
        v36 = v32 & 0x3FFF;
        a1[1] = v36;
        v37 = v32 & 0x1F;
        if ( v37 > 0x1D || (v32 & 0x3E0) > 0x3A0 )
        {
          *a1 = 9;
          a2[6] = (unsigned __int8 *)aTooManyLengthO;
          a1[8] = v32;
          a1[7] = v4;
          v84 = *a2;
          v85 = a2[2];
          a2[1] = v106;
          *a2 = v105;
          a2[2] = &v85[v105 - v84];
          a1[13] = v120;
          return sub_620136C0(a1, a2, -3);
        }
        v38 = a2;
        v39 = ((int (__cdecl *)(unsigned __int8 *, unsigned int, int))a2[8])(a2[10], ((v36 >> 5) & 0x1F) + v37 + 258, 4);
        a1[3] = v39;
        if ( !v39 )
        {
          a1[8] = v32;
          a1[7] = v4;
          v82 = *a2;
          v83 = a2[2];
          a2[1] = v106;
          *a2 = v105;
          a2[2] = &v83[v105 - v82];
          a1[13] = v120;
          return sub_620136C0(a1, a2, -4);
        }
        v40 = v32 >> 14;
        v4 -= 14;
        a1[2] = 0;
        *a1 = 4;
LABEL_57:
        if ( a1[2] < (unsigned int)((a1[1] >> 10) + 4) )
        {
          while ( v4 >= 3 )
          {
LABEL_62:
            v43 = v40 & 7;
            v4 -= 3;
            v40 >>= 3;
            *(_DWORD *)(a1[3] + 4 * dword_62026820[a1[2]]) = v43;
            v44 = a1[2] + 1;
            a1[2] = v44;
            if ( v44 >= (a1[1] >> 10) + 4 )
              goto LABEL_63;
          }
          v41 = v105;
          while ( v106 )
          {
            --v106;
            v42 = v4;
            v4 += 8;
            a3 = 0;
            v40 |= *v41++ << v42;
            v105 = v41;
            if ( v4 >= 3 )
              goto LABEL_62;
          }
          goto LABEL_107;
        }
LABEL_63:
        if ( a1[2] < 0x13u )
        {
          do
          {
            *(_DWORD *)(a1[3] + 4 * dword_62026820[a1[2]]) = 0;
            v45 = a1[2] + 1;
            a1[2] = v45;
          }
          while ( v45 < 0x13 );
        }
        v103 = a1[9];
        v102 = a1[3];
        a1[4] = 7;
        v108 = sub_62012F80(v102, a1 + 4, a1 + 5, v103, v38);
        if ( v108 )
        {
          ((void (__cdecl *)(unsigned __int8 *, _DWORD))v38[9])(v38[10], a1[3]);
          v88 = v108 == -3;
LABEL_112:
          if ( v88 )
            *a1 = 9;
          a1[8] = v40;
          a1[7] = v4;
          v91 = *v38;
          v38[1] = v106;
          v92 = v38[2];
          *v38 = v105;
          v38[2] = &v92[v105 - v91];
          a1[13] = v120;
          return sub_620136C0(a1, v38, v108);
        }
        a1[2] = 0;
        *a1 = 5;
LABEL_68:
        if ( a1[2] < ((a1[1] >> 5) & 0x1F) + (a1[1] & 0x1Fu) + 258 )
        {
          while ( 1 )
          {
            v46 = a1[4];
            if ( v4 < v46 )
              break;
LABEL_72:
            v48 = a1[5];
            v49 = v40 & dword_6202CA68[v46];
            v50 = *(unsigned __int8 *)(v48 + 8 * v49 + 1);
            v109 = v50;
            v51 = *(_DWORD *)(v48 + 8 * v49 + 4);
            v117 = v51;
            if ( v51 >= 0x10 )
            {
              v53 = 7;
              if ( v51 != 18 )
                v53 = v51 - 14;
              v111 = v53;
              v54 = -(v51 != 18);
              LOBYTE(v54) = v54 & 0xF8;
              v112 = v50 + v53;
              v55 = v54 + 11;
              if ( v4 < v50 + v53 )
              {
                while ( v106 )
                {
                  a3 = 0;
                  --v106;
                  v56 = *v105 << v4;
                  v4 += 8;
                  v40 |= v56;
                  ++v105;
                  if ( v4 >= v112 )
                  {
                    v50 = v109;
                    goto LABEL_80;
                  }
                }
                goto LABEL_107;
              }
LABEL_80:
              v57 = v40 >> v50;
              v58 = (v57 & dword_6202CA68[v111]) + v55;
              v40 = v57 >> v111;
              v110 = v58;
              v4 -= v50 + v111;
              v111 = a1[2];
              if ( v111 + v58 > ((a1[1] >> 5) & 0x1F) + (a1[1] & 0x1Fu) + 258 )
                goto LABEL_110;
              if ( v117 == 16 )
              {
                v52 = v111;
                if ( !v111 )
                {
LABEL_110:
                  ((void (__cdecl *)(unsigned __int8 *, _DWORD))v38[9])(v38[10], a1[3]);
                  *a1 = 9;
                  v38[6] = (unsigned __int8 *)aInvalidBitLeng;
                  a1[8] = v40;
                  a1[7] = v4;
                  v89 = *v38;
                  v38[1] = v106;
                  v90 = v38[2];
                  *v38 = v105;
                  v38[2] = &v90[v105 - v89];
                  a1[13] = v120;
                  return sub_620136C0(a1, v38, -3);
                }
                v59 = *(_DWORD *)(a1[3] + 4 * v111 - 4);
              }
              else
              {
                v52 = v111;
                v59 = 0;
              }
              do
              {
                ++v52;
                *(_DWORD *)(a1[3] + 4 * v52 - 4) = v59;
                --v110;
              }
              while ( v110 );
            }
            else
            {
              v4 -= v50;
              v40 >>= v50;
              *(_DWORD *)(a1[3] + 4 * a1[2]) = v51;
              v52 = a1[2] + 1;
            }
            a1[2] = v52;
            if ( a1[2] >= ((a1[1] >> 5) & 0x1F) + (a1[1] & 0x1Fu) + 258 )
              goto LABEL_87;
          }
          while ( v106 )
          {
            a3 = 0;
            --v106;
            v47 = *v105 << v4;
            v4 += 8;
            v40 |= v47;
            ++v105;
            if ( v4 >= v46 )
              goto LABEL_72;
          }
LABEL_107:
          a1[8] = v40;
          a1[7] = v4;
          v86 = v38[2];
          v87 = (unsigned __int8 *)(v105 - *v38);
          *v38 = v105;
          v38[2] = &v86[(_DWORD)v87];
          v38[1] = 0;
          a1[13] = v120;
          return sub_620136C0(a1, v38, a3);
        }
LABEL_87:
        v60 = a1[1];
        v104 = a1[9];
        v101 = a1[3];
        a1[5] = 0;
        v112 = 9;
        v111 = 6;
        v108 = sub_62013500((v60 & 0x1F) + 257, ((v60 >> 5) & 0x1F) + 1, v101, &v112, &v111, &v119, &v118, v104, v38);
        ((void (__cdecl *)(unsigned __int8 *, _DWORD))v38[9])(v38[10], a1[3]);
        if ( v108 )
        {
          v88 = v108 == -3;
          goto LABEL_112;
        }
        v61 = sub_62011C50(v112, v111, v119, v118, v38);
        if ( !v61 )
        {
          a1[8] = v40;
          a1[7] = v4;
          v93 = *v38;
          v38[1] = v106;
          v38[2] += v105 - v93;
          *v38 = v105;
          a1[13] = v120;
          return sub_620136C0(a1, v38, -4);
        }
        a1[1] = v61;
        *a1 = 6;
LABEL_91:
        a1[8] = v40;
        a1[7] = v4;
        v62 = *v38;
        v38[1] = v106;
        v63 = v38[2];
        *v38 = v105;
        v38[2] = &v63[v105 - v62];
        a1[13] = v120;
        v64 = sub_62011C90(a1, v38, a3);
        if ( v64 != 1 )
          return sub_620136C0(a1, v38, v64);
        a3 = 0;
        sub_62012440(a1[1], v38);
        v65 = (char *)a1[13];
        v66 = *v38;
        v4 = a1[7];
        v107 = a1[8];
        v67 = a1[12];
        v105 = *v38;
        v106 = v38[1];
        v120 = v65;
        if ( (unsigned int)v65 >= v67 )
          v68 = a1[11] - (_DWORD)v65;
        else
          v68 = v67 - (_DWORD)v65 - 1;
        v111 = v68;
        if ( !a1[6] )
        {
          *a1 = 0;
          continue;
        }
        *a1 = 7;
LABEL_118:
        a1[13] = v65;
        v64 = sub_620136C0(a1, v38, a3);
        v94 = (char *)a1[13];
        if ( (char *)a1[12] != v94 )
        {
          a1[7] = v4;
          a1[8] = v107;
          v95 = *v38;
          v38[1] = v106;
          *v38 = v66;
          v38[2] += v66 - v95;
          a1[13] = v94;
          return sub_620136C0(a1, v38, v64);
        }
        *a1 = 8;
LABEL_123:
        a1[8] = v107;
        a1[7] = v4;
        v96 = *v38;
        v38[1] = v106;
        v38[2] += v66 - v96;
        *v38 = v66;
        a1[13] = v94;
        return sub_620136C0(a1, v38, 1);
      case 4:
        v40 = v107;
        v38 = a2;
        goto LABEL_57;
      case 5:
        v40 = v107;
        v38 = a2;
        goto LABEL_68;
      case 6:
        v40 = v107;
        v38 = a2;
        goto LABEL_91;
      case 7:
        v65 = v120;
        v66 = v105;
        v38 = a2;
        goto LABEL_118;
      case 8:
        v94 = v120;
        v66 = v105;
        v38 = a2;
        goto LABEL_123;
      case 9:
        a1[8] = v107;
        a1[7] = v4;
        v97 = *a2;
        v98 = a2[2];
        a2[1] = v106;
        *a2 = v105;
        a2[2] = &v98[v105 - v97];
        a1[13] = v120;
        return sub_620136C0(a1, a2, -3);
      default:
        a1[8] = v107;
        a1[7] = v4;
        v99 = *a2;
        v100 = a2[2];
        a2[1] = v106;
        *a2 = v105;
        a2[2] = &v100[v105 - v99];
        a1[13] = v120;
        return sub_620136C0(a1, a2, -2);
    }
  }
}

/* ===== sub_62011BC0 ===== */
/* 62011BC0..62011BF9  57 B */
int __cdecl sub_62011BC0(_DWORD *a1, int a2)
{
  sub_62010DA0(a1, a2, 0);
  (*(void (__cdecl **)(_DWORD, _DWORD))(a2 + 36))(*(_DWORD *)(a2 + 40), a1[10]);
  (*(void (__cdecl **)(_DWORD, _DWORD))(a2 + 36))(*(_DWORD *)(a2 + 40), a1[9]);
  (*(void (__cdecl **)(_DWORD, _DWORD *))(a2 + 36))(*(_DWORD *)(a2 + 40), a1);
  return 0;
}

/* ===== sub_62011C00 ===== */
/* 62011C00..62011C31  49 B */
int __cdecl sub_62011C00(int a1, const void *a2, unsigned int a3)
{
  int result; // eax
  unsigned int v4; // ecx

  result = a1;
  qmemcpy(*(void **)(a1 + 40), a2, a3);
  v4 = a3 + *(_DWORD *)(a1 + 40);
  *(_DWORD *)(a1 + 52) = v4;
  *(_DWORD *)(a1 + 48) = v4;
  return result;
}

/* ===== sub_62011C40 ===== */
/* 62011C40..62011C4D  13 B */
BOOL __cdecl sub_62011C40(_DWORD *a1)
{
  return *a1 == 1;
}

/* ===== sub_62011C50 ===== */
/* 62011C50..62011C89  57 B */
int __cdecl sub_62011C50(char a1, char a2, int a3, int a4, int a5)
{
  int result; // eax

  result = (*(int (__cdecl **)(_DWORD, int, int))(a5 + 32))(*(_DWORD *)(a5 + 40), 1, 28);
  if ( result )
  {
    *(_BYTE *)(result + 16) = a1;
    *(_BYTE *)(result + 17) = a2;
    *(_DWORD *)result = 0;
    *(_DWORD *)(result + 20) = a3;
    *(_DWORD *)(result + 24) = a4;
  }
  return result;
}

/* ===== sub_62011C90 ===== */
/* 62011C90..6201240F  1919 B */
int __cdecl sub_62011C90(_DWORD *a1, unsigned __int8 **a2, int a3)
{
  _DWORD *v5; // eax
  unsigned __int8 *v6; // ebp
  unsigned int v7; // ebx
  unsigned int v8; // ecx
  _BYTE *v9; // edx
  int v10; // ecx
  unsigned __int8 *v11; // ebx
  unsigned __int8 *v12; // ecx
  int v13; // eax
  unsigned int v14; // ecx
  int v15; // ecx
  int v16; // ecx
  unsigned int v17; // eax
  char v18; // cl
  int v19; // ecx
  int v20; // ecx
  int v21; // ecx
  int v22; // ecx
  unsigned int v23; // eax
  char v24; // cl
  int v25; // ecx
  int v26; // ecx
  unsigned int v27; // eax
  char v28; // cl
  int v29; // ecx
  int v30; // ecx
  int v31; // ecx
  unsigned int v32; // eax
  char v33; // cl
  int v34; // ecx
  unsigned int v35; // eax
  unsigned int v36; // eax
  unsigned int v37; // ecx
  int v38; // eax
  int v39; // eax
  unsigned int v40; // eax
  int v41; // ecx
  unsigned int v42; // ecx
  int v43; // eax
  int v44; // ecx
  unsigned int v45; // eax
  unsigned int v46; // ecx
  int v47; // eax
  int v48; // eax
  unsigned int v49; // eax
  int v50; // ecx
  unsigned int v51; // ecx
  int v52; // eax
  unsigned __int8 *v53; // eax
  unsigned __int8 *v54; // ecx
  unsigned __int8 *v56; // ebx
  unsigned __int8 *v57; // ebx
  unsigned __int8 *v58; // ecx
  int v59; // eax
  unsigned __int8 *v60; // ebx
  unsigned __int8 *v61; // ebx
  unsigned __int8 *v62; // ebx
  _DWORD *v63; // [esp+10h] [ebp-10h]
  unsigned int v64; // [esp+14h] [ebp-Ch]
  unsigned int v65; // [esp+18h] [ebp-8h]
  unsigned __int8 *v66; // [esp+18h] [ebp-8h]
  unsigned int v67; // [esp+18h] [ebp-8h]
  unsigned int v68; // [esp+18h] [ebp-8h]
  unsigned int v69; // [esp+18h] [ebp-8h]
  _BYTE *v70; // [esp+1Ch] [ebp-4h]
  unsigned int v71; // [esp+24h] [ebp+4h]
  unsigned int v72; // [esp+28h] [ebp+8h]
  int v73; // [esp+2Ch] [ebp+Ch]

  v5 = (_DWORD *)a1[1];
  v6 = *a2;
  v7 = a1[7];
  v72 = (unsigned int)a2[1];
  v8 = a1[12];
  v71 = a1[8];
  v9 = (_BYTE *)a1[13];
  v63 = v5;
  if ( (unsigned int)v9 >= v8 )
    v10 = a1[11] - (_DWORD)v9;
  else
    v10 = v8 - (_DWORD)v9 - 1;
  v64 = v10;
  while ( 2 )
  {
    switch ( *v5 )
    {
      case 0:
        if ( v64 >= 0x102 && v72 >= 0xA )
        {
          a1[8] = v71;
          a1[7] = v7;
          v11 = *a2;
          a2[1] = (unsigned __int8 *)v72;
          v12 = a2[2];
          *a2 = v6;
          a2[2] = &v12[v6 - v11];
          a1[13] = v9;
          v13 = sub_62012460(*((unsigned __int8 *)v63 + 16), *((unsigned __int8 *)v63 + 17), v63[5], v63[6], a1, a2);
          v6 = *a2;
          v7 = a1[7];
          v72 = (unsigned int)a2[1];
          v14 = a1[12];
          v71 = a1[8];
          v9 = (_BYTE *)a1[13];
          a3 = v13;
          v15 = (unsigned int)v9 >= v14 ? a1[11] - (_DWORD)v9 : v14 - (_DWORD)v9 - 1;
          v64 = v15;
          if ( v13 )
          {
            *v63 = v13 != 1 ? 9 : 7;
            v5 = v63;
            continue;
          }
        }
        v5 = v63;
        v16 = *((unsigned __int8 *)v63 + 16);
        *v63 = 1;
        v63[3] = v16;
        v63[2] = v63[5];
        goto LABEL_14;
      case 1:
LABEL_14:
        v17 = v5[3];
        v65 = v17;
        if ( v7 >= v17 )
          goto LABEL_17;
        do
        {
          if ( !v72 )
            goto LABEL_86;
          v18 = v7;
          --v72;
          v7 += 8;
          a3 = 0;
          v19 = (*v6 << v18) | v71;
          v17 = v65;
          ++v6;
          v71 = v19;
        }
        while ( v7 < v65 );
LABEL_17:
        v66 = (unsigned __int8 *)(v63[2] + 8 * (v71 & dword_6202CA68[v17]));
        v20 = v66[1];
        v71 >>= v20;
        v7 -= v20;
        v21 = *v66;
        if ( *v66 )
        {
          if ( (v21 & 0x10) != 0 )
          {
            v5 = v63;
            v63[2] = v21 & 0xF;
            v22 = *((_DWORD *)v66 + 1);
            *v63 = 2;
            v63[1] = v22;
          }
          else
          {
            if ( (v21 & 0x40) == 0 )
              goto LABEL_22;
            v5 = v63;
            if ( (v21 & 0x20) == 0 )
            {
              *v63 = 9;
              a2[6] = (unsigned __int8 *)aInvalidLiteral;
LABEL_88:
              a1[8] = v71;
              a1[7] = v7;
              v56 = *a2;
              a2[1] = (unsigned __int8 *)v72;
              a2[2] += v6 - v56;
              *a2 = v6;
              a1[13] = v9;
              return sub_620136C0(a1, a2, -3);
            }
            *v63 = 7;
          }
        }
        else
        {
          v5 = v63;
          v63[2] = *((_DWORD *)v66 + 1);
          *v63 = 6;
        }
        continue;
      case 2:
        v23 = v5[2];
        v67 = v23;
        if ( v7 >= v23 )
          goto LABEL_28;
        do
        {
          if ( !v72 )
            goto LABEL_86;
          v24 = v7;
          --v72;
          v7 += 8;
          a3 = 0;
          v25 = (*v6 << v24) | v71;
          v23 = v67;
          ++v6;
          v71 = v25;
        }
        while ( v7 < v67 );
LABEL_28:
        v63[1] += v71 & dword_6202CA68[v23];
        v71 >>= v67;
        v7 -= v67;
        v5 = v63;
        v26 = *((unsigned __int8 *)v63 + 17);
        *v63 = 3;
        v63[3] = v26;
        v63[2] = v63[6];
LABEL_29:
        v27 = v5[3];
        v68 = v27;
        if ( v7 < v27 )
        {
          while ( v72 )
          {
            v28 = v7;
            --v72;
            v7 += 8;
            a3 = 0;
            v29 = (*v6 << v28) | v71;
            v27 = v68;
            ++v6;
            v71 = v29;
            if ( v7 >= v68 )
              goto LABEL_32;
          }
LABEL_86:
          a1[7] = v7;
          a1[8] = v71;
          v53 = a2[2];
          v54 = (unsigned __int8 *)(v6 - *a2);
          a2[1] = 0;
          *a2 = v6;
          a2[2] = &v53[(_DWORD)v54];
          a1[13] = v9;
          return sub_620136C0(a1, a2, a3);
        }
LABEL_32:
        v66 = (unsigned __int8 *)(v63[2] + 8 * (v71 & dword_6202CA68[v27]));
        v30 = v66[1];
        v7 -= v30;
        v71 >>= v30;
        v21 = *v66;
        if ( (v21 & 0x10) != 0 )
        {
          v5 = v63;
          v63[2] = v21 & 0xF;
          v31 = *((_DWORD *)v66 + 1);
          *v63 = 4;
          v63[3] = v31;
        }
        else
        {
          if ( (v21 & 0x40) != 0 )
          {
            *v63 = 9;
            a2[6] = (unsigned __int8 *)aInvalidDistanc;
            goto LABEL_88;
          }
LABEL_22:
          v63[3] = v21;
          v5 = v63;
          v63[2] = &v66[8 * *((_DWORD *)v66 + 1)];
        }
        continue;
      case 3:
        goto LABEL_29;
      case 4:
        v32 = v5[2];
        v69 = v32;
        if ( v7 >= v32 )
          goto LABEL_39;
        do
        {
          if ( !v72 )
            goto LABEL_86;
          v33 = v7;
          --v72;
          v7 += 8;
          a3 = 0;
          v34 = (*v6 << v33) | v71;
          v32 = v69;
          ++v6;
          v71 = v34;
        }
        while ( v7 < v69 );
LABEL_39:
        v63[3] += v71 & dword_6202CA68[v32];
        v71 >>= v69;
        v7 -= v69;
        *v63 = 5;
LABEL_40:
        v35 = v63[3];
        if ( (unsigned int)&v9[-a1[10]] >= v35 )
          v70 = &v9[-v35];
        else
          v70 = &v9[a1[11] - a1[10] - v63[3]];
        v5 = v63;
        if ( !v63[1] )
        {
LABEL_65:
          *v5 = 0;
          continue;
        }
        while ( v64 )
        {
LABEL_62:
          ++v9;
          a3 = 0;
          *(v9 - 1) = *v70++;
          --v64;
          if ( v70 == (_BYTE *)a1[11] )
            v70 = (_BYTE *)a1[10];
          v44 = v5[1] - 1;
          v5[1] = v44;
          if ( !v44 )
            goto LABEL_65;
        }
        if ( v9 == (_BYTE *)a1[11] )
        {
          v36 = a1[12];
          v37 = a1[10];
          if ( v36 != v37 )
          {
            v9 = (_BYTE *)a1[10];
            v38 = v37 >= v36 ? a1[11] - v37 : v36 - v37 - 1;
            v64 = v38;
            if ( v38 )
              goto LABEL_61;
          }
        }
        a1[13] = v9;
        v39 = sub_620136C0(a1, a2, a3);
        v9 = (_BYTE *)a1[13];
        v73 = v39;
        v40 = a1[12];
        if ( (unsigned int)v9 >= v40 )
          v41 = a1[11] - (_DWORD)v9;
        else
          v41 = v40 - (_DWORD)v9 - 1;
        v64 = v41;
        if ( v9 == (_BYTE *)a1[11] )
        {
          v42 = a1[10];
          if ( v40 != v42 )
          {
            v9 = (_BYTE *)a1[10];
            if ( v42 >= v40 )
              v43 = a1[11] - v42;
            else
              v43 = v40 - v42 - 1;
            v64 = v43;
          }
        }
        if ( v64 )
        {
LABEL_61:
          v5 = v63;
          goto LABEL_62;
        }
LABEL_89:
        a1[8] = v71;
        a1[7] = v7;
        v57 = *a2;
        a2[1] = (unsigned __int8 *)v72;
        v58 = a2[2];
        *a2 = v6;
        a2[2] = &v58[v6 - v57];
        a1[13] = v9;
        return sub_620136C0(a1, a2, v73);
      case 5:
        goto LABEL_40;
      case 6:
        if ( v64 )
          goto LABEL_84;
        if ( v9 != (_BYTE *)a1[11]
          || (v45 = a1[12], v46 = a1[10], v45 == v46)
          || ((v9 = (_BYTE *)a1[10], v46 >= v45) ? (v47 = a1[11] - v46) : (v47 = v45 - v46 - 1), (v64 = v47) == 0) )
        {
          a1[13] = v9;
          v48 = sub_620136C0(a1, a2, a3);
          v9 = (_BYTE *)a1[13];
          v73 = v48;
          v49 = a1[12];
          if ( (unsigned int)v9 >= v49 )
            v50 = a1[11] - (_DWORD)v9;
          else
            v50 = v49 - (_DWORD)v9 - 1;
          v64 = v50;
          if ( v9 == (_BYTE *)a1[11] )
          {
            v51 = a1[10];
            if ( v49 != v51 )
            {
              v9 = (_BYTE *)a1[10];
              if ( v51 >= v49 )
                v52 = a1[11] - v51;
              else
                v52 = v49 - v51 - 1;
              v64 = v52;
            }
          }
          if ( !v64 )
            goto LABEL_89;
        }
        v5 = v63;
LABEL_84:
        a3 = 0;
        *v9++ = *((_BYTE *)v5 + 8);
        --v64;
        *v5 = 0;
        continue;
      case 7:
        if ( v7 > 7 )
        {
          v7 -= 8;
          --v6;
          ++v72;
        }
        a1[13] = v9;
        v59 = sub_620136C0(a1, a2, a3);
        v9 = (_BYTE *)a1[13];
        if ( (_BYTE *)a1[12] == v9 )
        {
          *v63 = 8;
LABEL_95:
          a1[8] = v71;
          a1[7] = v7;
          v61 = *a2;
          a2[1] = (unsigned __int8 *)v72;
          a2[2] += v6 - v61;
          *a2 = v6;
          a1[13] = v9;
          return sub_620136C0(a1, a2, 1);
        }
        else
        {
          a1[7] = v7;
          a1[8] = v71;
          v60 = *a2;
          a2[1] = (unsigned __int8 *)v72;
          a2[2] += v6 - v60;
          *a2 = v6;
          a1[13] = v9;
          return sub_620136C0(a1, a2, v59);
        }
      case 8:
        goto LABEL_95;
      case 9:
        goto LABEL_88;
      default:
        a1[8] = v71;
        a1[7] = v7;
        v62 = *a2;
        a2[1] = (unsigned __int8 *)v72;
        a2[2] += v6 - v62;
        *a2 = v6;
        a1[13] = v9;
        return sub_620136C0(a1, a2, -2);
    }
  }
}

/* ===== sub_62012440 ===== */
/* 62012440..62012454  20 B */
int __cdecl sub_62012440(int a1, int a2)
{
  return (*(int (__cdecl **)(_DWORD, int))(a2 + 36))(*(_DWORD *)(a2 + 40), a1);
}

/* ===== sub_62012460 ===== */
/* 62012460..620127EF  911 B */
int __cdecl sub_62012460(int a1, int a2, int a3, int a4, _DWORD *a5, unsigned __int8 **a6)
{
  _BYTE *v6; // ebx
  unsigned int v7; // esi
  unsigned int v8; // edx
  unsigned __int8 **v9; // edi
  unsigned __int8 *v10; // ebp
  unsigned int v11; // eax
  int v12; // esi
  int v13; // ebx
  _BYTE *v14; // esi
  int v15; // ecx
  int v16; // ecx
  int v17; // ecx
  int v18; // ebx
  unsigned int v19; // eax
  unsigned int i; // edx
  int v21; // esi
  int v22; // ebx
  int v23; // esi
  int v24; // ecx
  int v25; // ecx
  int v26; // ecx
  unsigned int j; // ebx
  char v28; // cl
  unsigned int v29; // edi
  int v30; // esi
  _BYTE *v31; // ecx
  _BYTE *v32; // esi
  unsigned int v33; // edi
  int v34; // ecx
  unsigned int v35; // ebx
  unsigned int v36; // ecx
  unsigned int v37; // esi
  unsigned int v38; // ecx
  unsigned __int8 *v39; // ebp
  unsigned __int8 *v40; // edx
  int v41; // ecx
  unsigned int v43; // ecx
  unsigned __int8 *v44; // ebp
  unsigned __int8 *v45; // edx
  unsigned __int8 *v46; // ecx
  unsigned __int8 *v47; // ebp
  unsigned __int8 *v48; // edx
  unsigned __int8 *v49; // ecx
  unsigned int v50; // [esp+10h] [ebp-14h]
  _BYTE *v51; // [esp+14h] [ebp-10h]
  unsigned int v52; // [esp+18h] [ebp-Ch]
  int v53; // [esp+1Ch] [ebp-8h]
  int v54; // [esp+20h] [ebp-4h]
  unsigned int v55; // [esp+28h] [ebp+4h]

  v6 = (_BYTE *)a5[13];
  v7 = a5[12];
  v8 = a5[8];
  v9 = a6;
  v51 = v6;
  v10 = *a6;
  v50 = (unsigned int)a6[1];
  v11 = a5[7];
  if ( (unsigned int)v6 >= v7 )
    v52 = a5[11] - (_DWORD)v6;
  else
    v52 = v7 - (_DWORD)v6 - 1;
  v53 = dword_6202CA68[a1];
  v54 = dword_6202CA68[a2];
  while ( 1 )
  {
    for ( ; v11 < 0x14; ++v10 )
    {
      --v50;
      v12 = *v10 << v11;
      v11 += 8;
      v8 |= v12;
    }
    v13 = *(unsigned __int8 *)(a3 + 8 * (v8 & v53));
    v14 = (_BYTE *)(a3 + 8 * (v8 & v53));
    if ( *v14 )
      break;
LABEL_27:
    v34 = (unsigned __int8)v14[1];
    v8 >>= v34;
    v11 -= v34;
    *v51++ = v14[4];
    --v52;
LABEL_28:
    if ( v52 < 0x102 || v50 < 0xA )
    {
      v38 = (unsigned int)&v9[1][-v50];
      if ( v11 >> 3 < v38 )
        v38 = v11 >> 3;
      v39 = &v10[-v38];
      a5[8] = v8;
      a5[7] = v11 - 8 * v38;
      v40 = *v9;
      v9[1] = (unsigned __int8 *)(v50 + v38);
      v41 = (int)&v9[2][v39 - v40];
      *v9 = v39;
      v9[2] = (unsigned __int8 *)v41;
      a5[13] = v51;
      return 0;
    }
  }
  v15 = (unsigned __int8)v14[1];
  v8 >>= v15;
  v11 -= v15;
  if ( (v13 & 0x10) != 0 )
  {
LABEL_12:
    v18 = v13 & 0xF;
    v19 = v11 - v18;
    v55 = *((_DWORD *)v14 + 1) + (v8 & dword_6202CA68[v18]);
    for ( i = v8 >> v18; v19 < 0xF; ++v10 )
    {
      --v50;
      v21 = *v10 << v19;
      v19 += 8;
      i |= v21;
    }
    v22 = *(unsigned __int8 *)(a4 + 8 * (i & v54));
    v23 = a4 + 8 * (i & v54);
    v24 = *(unsigned __int8 *)(v23 + 1);
    v8 = i >> v24;
    v11 = v19 - v24;
    if ( (v22 & 0x10) == 0 )
    {
      while ( (v22 & 0x40) == 0 )
      {
        v25 = *(_DWORD *)(v23 + 4) + (v8 & dword_6202CA68[v22]);
        v22 = *(unsigned __int8 *)(v23 + 8 * v25);
        v23 += 8 * v25;
        v26 = *(unsigned __int8 *)(v23 + 1);
        v8 >>= v26;
        v11 -= v26;
        if ( (v22 & 0x10) != 0 )
          goto LABEL_17;
      }
      v35 = v50;
      v36 = (unsigned int)&v9[1][-v50];
      v37 = v11 >> 3;
      v9[6] = (unsigned __int8 *)aInvalidDistanc;
      if ( v11 >> 3 < v36 )
LABEL_41:
        v36 = v37;
LABEL_42:
      v47 = &v10[-v36];
      a5[8] = v8;
      a5[7] = v11 - 8 * v36;
      v48 = *v9;
      v9[1] = (unsigned __int8 *)(v35 + v36);
      v49 = v9[2];
      *v9 = v47;
      v9[2] = &v49[v47 - v48];
      a5[13] = v51;
      return -3;
    }
LABEL_17:
    for ( j = v22 & 0xF; v11 < j; ++v10 )
    {
      --v50;
      v28 = v11;
      v11 += 8;
      v8 |= *v10 << v28;
    }
    v29 = *(_DWORD *)(v23 + 4) + (v8 & dword_6202CA68[j]);
    v8 >>= j;
    v11 -= j;
    v52 -= v55;
    v30 = a5[10];
    v31 = v51;
    if ( (unsigned int)&v51[-v30] < v29 )
    {
      v33 = v29 + v30 - (_DWORD)v51;
      v32 = (_BYTE *)(a5[11] - v33);
      if ( v55 > v33 )
      {
        v55 -= v33;
        do
        {
          *v31++ = *v32++;
          --v33;
        }
        while ( v33 );
        v32 = (_BYTE *)a5[10];
      }
    }
    else
    {
      *v51 = v51[-v29];
      v31 = v51 + 2;
      v32 = &v51[-v29 + 2];
      v51[1] = v51[-v29 + 1];
      v55 -= 2;
    }
    do
    {
      *v31++ = *v32++;
      --v55;
    }
    while ( v55 );
    v9 = a6;
    v51 = v31;
    goto LABEL_28;
  }
  while ( (v13 & 0x40) == 0 )
  {
    v16 = *((_DWORD *)v14 + 1) + (v8 & dword_6202CA68[v13]);
    v13 = (unsigned __int8)v14[8 * v16];
    v14 += 8 * v16;
    if ( !v13 )
      goto LABEL_27;
    v17 = (unsigned __int8)v14[1];
    v8 >>= v17;
    v11 -= v17;
    if ( (v13 & 0x10) != 0 )
      goto LABEL_12;
  }
  if ( (v13 & 0x20) == 0 )
  {
    v35 = v50;
    v36 = (unsigned int)&v9[1][-v50];
    v37 = v11 >> 3;
    v9[6] = (unsigned __int8 *)aInvalidLiteral;
    if ( v11 >> 3 < v36 )
      goto LABEL_41;
    goto LABEL_42;
  }
  v43 = (unsigned int)&v9[1][-v50];
  if ( v11 >> 3 < v43 )
    v43 = v11 >> 3;
  v44 = &v10[-v43];
  a5[8] = v8;
  a5[7] = v11 - 8 * v43;
  v45 = *v9;
  v9[1] = (unsigned __int8 *)(v50 + v43);
  v46 = v9[2];
  *v9 = v44;
  v9[2] = &v46[v44 - v45];
  a5[13] = v51;
  return 1;
}

/* ===== sub_620127F0 ===== */
/* 620127F0..62012832  66 B */
int __cdecl sub_620127F0(_DWORD *a1)
{
  _DWORD *v1; // ecx

  if ( !a1 )
    return -2;
  v1 = (_DWORD *)a1[7];
  if ( !v1 )
    return -2;
  a1[5] = 0;
  a1[2] = 0;
  a1[6] = 0;
  *v1 = v1[3] != 0 ? 7 : 0;
  sub_62010DA0(*(_DWORD **)(a1[7] + 20), (int)a1, 0);
  return 0;
}

/* ===== sub_62012840 ===== */
/* 62012840..62012888  72 B */
int __cdecl sub_62012840(_DWORD *a1)
{
  int v1; // eax
  _DWORD *v2; // eax

  if ( !a1 )
    return -2;
  v1 = a1[7];
  if ( !v1 || !a1[9] )
    return -2;
  v2 = *(_DWORD **)(v1 + 20);
  if ( v2 )
    sub_62011BC0(v2, (int)a1);
  ((void (__cdecl *)(_DWORD, _DWORD))a1[9])(a1[10], a1[7]);
  a1[7] = 0;
  return 0;
}

/* ===== sub_62012890 ===== */
/* 62012890..6201299E  270 B */
int __cdecl sub_62012890(_DWORD *a1, int a2, _BYTE *a3, int a4)
{
  int v5; // eax
  int v6; // eax
  int v7; // ecx

  if ( !a3 || *a3 != a113[0] || a4 != 56 )
    return -6;
  if ( !a1 )
    return -2;
  v5 = a1[8];
  a1[6] = 0;
  if ( !v5 )
  {
    a1[8] = sub_620161A0;
    a1[10] = 0;
  }
  if ( !a1[9] )
    a1[9] = sub_620161C0;
  v6 = ((int (__cdecl *)(_DWORD, int, int))a1[8])(a1[10], 1, 24);
  a1[7] = v6;
  if ( !v6 )
    return -4;
  v7 = a2;
  *(_DWORD *)(v6 + 20) = 0;
  *(_DWORD *)(a1[7] + 12) = 0;
  if ( a2 < 0 )
  {
    v7 = -a2;
    *(_DWORD *)(a1[7] + 12) = 1;
  }
  if ( v7 < 8 || v7 > 15 )
  {
    sub_62012840(a1);
    return -2;
  }
  else
  {
    *(_DWORD *)(a1[7] + 16) = v7;
    *(_DWORD *)(a1[7] + 20) = sub_62010E20(
                                (int)a1,
                                *(_DWORD *)(a1[7] + 12) == 0 ? (unsigned int)sub_6200E2C0 : 0,
                                1 << v7);
    if ( *(_DWORD *)(a1[7] + 20) )
    {
      sub_620127F0(a1);
      return 0;
    }
    else
    {
      sub_62012840(a1);
      return -4;
    }
  }
}

/* ===== sub_620129C0 ===== */
/* 620129C0..62012DB7  1015 B */
int __cdecl sub_620129C0(unsigned __int8 **a1, int a2)
{
  int v2; // edi
  unsigned int v3; // ebx
  unsigned __int8 *v4; // eax
  unsigned __int8 *v5; // ecx
  unsigned __int8 *v6; // eax
  int v7; // ecx
  unsigned __int8 *v8; // edx
  unsigned __int8 *v9; // edx
  unsigned __int8 *v10; // eax
  unsigned __int8 *v11; // ebx
  int v12; // ecx
  unsigned __int8 *v13; // eax
  int v14; // eax
  unsigned __int8 *v15; // eax
  unsigned __int8 *v16; // eax
  unsigned __int8 *v17; // edx
  unsigned __int8 *v18; // eax
  unsigned __int8 *v19; // ecx
  unsigned __int8 *v20; // eax
  unsigned __int8 *v21; // ecx
  unsigned __int8 *v22; // eax
  unsigned __int8 *v23; // ecx
  int v24; // edx
  unsigned __int8 *v25; // eax
  unsigned __int8 *v26; // eax
  unsigned __int8 *v27; // edx
  unsigned __int8 *v28; // eax
  unsigned __int8 *v30; // ecx
  unsigned __int8 *v31; // ecx
  unsigned __int8 *v32; // eax
  unsigned __int8 *v33; // edx
  unsigned __int8 *v34; // edx
  unsigned __int8 *v35; // eax
  unsigned __int8 *v36; // ecx
  unsigned __int8 *v37; // eax
  unsigned __int8 *v38; // ecx
  int v39; // edx
  unsigned __int8 *v40; // eax
  unsigned __int8 *v41; // eax
  unsigned __int8 *v42; // eax
  unsigned int v43; // [esp+18h] [ebp+8h]

  if ( !a1 || !a1[7] || !*a1 )
    return -2;
  v2 = -5;
  v3 = a2 != 4 ? 0 : 0xFFFFFFFB;
  v43 = v3;
  while ( 2 )
  {
    v4 = a1[7];
    switch ( *(_DWORD *)v4 )
    {
      case 0:
        v5 = a1[1];
        if ( !v5 )
          return v2;
        a1[1] = v5 - 1;
        v2 = v3;
        ++a1[2];
        *((_DWORD *)v4 + 1) = **a1;
        v6 = a1[7];
        v7 = *((_DWORD *)v6 + 1) & 0xF;
        ++*a1;
        if ( (_BYTE)v7 != 8 )
        {
          *(_DWORD *)v6 = 13;
          v8 = a1[7];
          a1[6] = (unsigned __int8 *)aUnknownCompres;
          *((_DWORD *)v8 + 1) = 5;
          continue;
        }
        if ( (unsigned int)((*((_DWORD *)v6 + 1) >> 4) + 8) > *((_DWORD *)v6 + 4) )
        {
          *(_DWORD *)v6 = 13;
          v9 = a1[7];
          a1[6] = (unsigned __int8 *)aInvalidWindowS;
          *((_DWORD *)v9 + 1) = 5;
          continue;
        }
        *(_DWORD *)v6 = 1;
LABEL_12:
        v10 = a1[1];
        if ( !v10 )
          return v2;
        a1[1] = v10 - 1;
        v2 = v3;
        v11 = a1[7];
        ++a1[2];
        v12 = *(*a1)++;
        if ( (v12 + (*((_DWORD *)v11 + 1) << 8)) % 0x1Fu )
        {
          *(_DWORD *)v11 = 13;
          v13 = a1[7];
          v3 = v43;
          a1[6] = (unsigned __int8 *)aIncorrectHeade;
          *((_DWORD *)v13 + 1) = 5;
          continue;
        }
        if ( (v12 & 0x20) == 0 )
        {
          *(_DWORD *)v11 = 7;
          v3 = v43;
          continue;
        }
        v3 = v43;
        *(_DWORD *)a1[7] = 2;
LABEL_35:
        v28 = a1[1];
        if ( !v28 )
          return v2;
        v30 = *a1;
        ++a1[2];
        a1[1] = v28 - 1;
        v2 = v3;
        *((_DWORD *)a1[7] + 2) = *v30 << 24;
        v31 = a1[7];
        ++*a1;
        *(_DWORD *)v31 = 3;
LABEL_38:
        v32 = a1[1];
        if ( !v32 )
          return v2;
        v33 = *a1;
        a1[1] = v32 - 1;
        ++a1[2];
        v2 = v3;
        *((_DWORD *)a1[7] + 2) += *v33 << 16;
        v34 = a1[7];
        ++*a1;
        *(_DWORD *)v34 = 4;
LABEL_41:
        v35 = a1[1];
        if ( !v35 )
          return v2;
        v36 = *a1;
        a1[1] = v35 - 1;
        ++a1[2];
        v2 = v3;
        *((_DWORD *)a1[7] + 2) += *v36 << 8;
        ++*a1;
        *(_DWORD *)a1[7] = 5;
LABEL_44:
        v37 = a1[1];
        if ( !v37 )
          return v2;
        v38 = *a1;
        v39 = (int)(a1[2] + 1);
        a1[1] = v37 - 1;
        v40 = a1[7];
        a1[2] = (unsigned __int8 *)v39;
        *((_DWORD *)v40 + 2) += *v38;
        ++*a1;
        v41 = a1[7];
        a1[12] = (unsigned __int8 *)*((_DWORD *)v41 + 2);
        *(_DWORD *)v41 = 6;
        return 2;
      case 1:
        goto LABEL_12;
      case 2:
        goto LABEL_35;
      case 3:
        goto LABEL_38;
      case 4:
        goto LABEL_41;
      case 5:
        goto LABEL_44;
      case 6:
        *(_DWORD *)a1[7] = 13;
        v42 = a1[7];
        a1[6] = (unsigned __int8 *)aNeedDictionary;
        *((_DWORD *)v42 + 1) = 0;
        return -2;
      case 7:
        v14 = sub_62010EC0(*((_DWORD **)v4 + 5), a1, v2);
        v2 = v14;
        if ( v14 == -3 )
        {
          *(_DWORD *)a1[7] = 13;
          *((_DWORD *)a1[7] + 1) = 0;
        }
        else
        {
          if ( !v14 )
            v2 = v3;
          if ( v2 != 1 )
            return v2;
          v2 = v3;
          sub_62010DA0(*((_DWORD **)a1[7] + 5), (int)a1, (_DWORD *)a1[7] + 1);
          v15 = a1[7];
          if ( *((_DWORD *)v15 + 3) )
          {
            *(_DWORD *)v15 = 12;
          }
          else
          {
            *(_DWORD *)v15 = 8;
LABEL_25:
            v16 = a1[1];
            if ( !v16 )
              return v2;
            v17 = a1[7];
            a1[1] = v16 - 1;
            ++a1[2];
            v2 = v3;
            *((_DWORD *)v17 + 2) = *(*a1)++ << 24;
            *(_DWORD *)a1[7] = 9;
LABEL_27:
            v18 = a1[1];
            if ( !v18 )
              return v2;
            v19 = *a1;
            ++a1[2];
            a1[1] = v18 - 1;
            v2 = v3;
            *((_DWORD *)a1[7] + 2) += *v19 << 16;
            ++*a1;
            *(_DWORD *)a1[7] = 10;
LABEL_29:
            v20 = a1[1];
            if ( !v20 )
              return v2;
            v21 = *a1;
            ++a1[2];
            a1[1] = v20 - 1;
            v2 = v3;
            *((_DWORD *)a1[7] + 2) += *v21 << 8;
            ++*a1;
            *(_DWORD *)a1[7] = 11;
LABEL_31:
            v22 = a1[1];
            if ( !v22 )
              return v2;
            v23 = *a1;
            v24 = (int)(a1[2] + 1);
            a1[1] = v22 - 1;
            v25 = a1[7];
            a1[2] = (unsigned __int8 *)v24;
            v2 = v3;
            *((_DWORD *)v25 + 2) += *v23;
            ++*a1;
            v26 = a1[7];
            if ( *((_DWORD *)v26 + 1) == *((_DWORD *)v26 + 2) )
            {
              *(_DWORD *)a1[7] = 12;
              return 1;
            }
            *(_DWORD *)v26 = 13;
            v27 = a1[7];
            a1[6] = (unsigned __int8 *)aIncorrectDataC;
            *((_DWORD *)v27 + 1) = 5;
          }
        }
        continue;
      case 8:
        goto LABEL_25;
      case 9:
        goto LABEL_27;
      case 0xA:
        goto LABEL_29;
      case 0xB:
        goto LABEL_31;
      case 0xC:
        return 1;
      case 0xD:
        return -3;
      default:
        return -2;
    }
  }
}

/* ===== sub_62012DF0 ===== */
/* 62012DF0..62012E72  130 B */
int __cdecl sub_62012DF0(int a1, unsigned __int8 *a2, unsigned int a3)
{
  unsigned int v3; // ebx
  _DWORD *v4; // eax
  unsigned __int8 *v5; // ebp
  int result; // eax
  int v7; // edx
  unsigned int v8; // eax

  v3 = a3;
  if ( !a1 )
    return -2;
  v4 = *(_DWORD **)(a1 + 28);
  if ( !v4 || *v4 != 6 )
    return -2;
  v5 = a2;
  if ( sub_6200E2C0(1u, a2, a3) != *(_DWORD *)(a1 + 48) )
    return -3;
  v7 = *(_DWORD *)(a1 + 28);
  *(_DWORD *)(a1 + 48) = 1;
  v8 = 1 << *(_DWORD *)(v7 + 16);
  if ( a3 >= v8 )
  {
    v3 = v8 - 1;
    v5 = &a2[a3 - (v8 - 1)];
  }
  sub_62011C00(*(_DWORD *)(v7 + 20), v5, v3);
  result = 0;
  **(_DWORD **)(a1 + 28) = 7;
  return result;
}

/* ===== sub_62012E80 ===== */
/* 62012E80..62012F44  196 B */
int __cdecl sub_62012E80(_DWORD *a1)
{
  _DWORD *v1; // eax
  int v2; // ebp
  int v4; // ebx
  _BYTE *v5; // edi
  _BYTE *v6; // ecx
  unsigned int v7; // eax
  int v8; // edi
  int v9; // edi
  int v10; // ebx
  _DWORD *v11; // eax

  if ( !a1 )
    return -2;
  v1 = (_DWORD *)a1[7];
  if ( !v1 )
    return -2;
  if ( *v1 != 13 )
  {
    *v1 = 13;
    *(_DWORD *)(a1[7] + 4) = 0;
  }
  v2 = a1[1];
  if ( !v2 )
    return -5;
  v4 = a1[7];
  v5 = (_BYTE *)*a1;
  v6 = (_BYTE *)*a1;
  v7 = *(_DWORD *)(v4 + 4);
  do
  {
    if ( v7 >= 4 )
      break;
    if ( *v6 == byte_6202686C[v7] )
      ++v7;
    else
      v7 = *v6 ? 0 : 4 - v7;
    ++v6;
    --v2;
  }
  while ( v2 );
  *a1 = v6;
  v8 = v6 - v5 + a1[2];
  a1[1] = v2;
  a1[2] = v8;
  *(_DWORD *)(v4 + 4) = v7;
  if ( v7 != 4 )
    return -3;
  v9 = a1[2];
  v10 = a1[5];
  sub_620127F0(a1);
  v11 = (_DWORD *)a1[7];
  a1[2] = v9;
  a1[5] = v10;
  *v11 = 7;
  return 0;
}

/* ===== sub_62012F80 ===== */
/* 62012F80..62013023  163 B */
int __cdecl sub_62012F80(int a1, _DWORD *a2, int a3, int a4, int a5)
{
  int v5; // ebx
  int v7; // eax
  int v8; // esi
  int v9; // [esp-10h] [ebp-1Ch]
  int v10; // [esp+8h] [ebp-4h] BYREF

  v10 = 0;
  v5 = (*(int (__cdecl **)(_DWORD, int, int))(a5 + 32))(*(_DWORD *)(a5 + 40), 19, 4);
  if ( !v5 )
    return -4;
  v7 = sub_62013030(a1, 19, 19, 0, 0, a3, a2, a4, &v10, v5);
  v8 = v7;
  if ( v7 == -3 )
  {
    v9 = *(_DWORD *)(a5 + 40);
    *(_DWORD *)(a5 + 24) = aOversubscribed;
    (*(void (__cdecl **)(int, int))(a5 + 36))(v9, v5);
    return -3;
  }
  else
  {
    if ( v7 == -5 || !*a2 )
    {
      *(_DWORD *)(a5 + 24) = aIncompleteDyna;
      v8 = -3;
    }
    (*(void (__cdecl **)(_DWORD, int))(a5 + 36))(*(_DWORD *)(a5 + 40), v5);
    return v8;
  }
}

/* ===== sub_62013030 ===== */
/* 62013030..620134F9  1225 B */
int __cdecl sub_62013030(
        int *a1,
        unsigned int a2,
        unsigned int a3,
        int a4,
        int a5,
        _DWORD *a6,
        unsigned int *a7,
        int a8,
        unsigned int *a9,
        unsigned int *a10)
{
  int *v10; // ecx
  unsigned int v11; // edi
  unsigned int v12; // edx
  int v13; // eax
  unsigned int v15; // ecx
  _DWORD *v16; // eax
  unsigned int v17; // ebp
  signed int v18; // eax
  unsigned int v19; // edx
  int *v20; // esi
  int v21; // esi
  _DWORD *v22; // ebx
  int v23; // esi
  int v24; // ebx
  int v25; // esi
  int v26; // ecx
  unsigned int v27; // edx
  int v28; // ebx
  int *v29; // edx
  unsigned int v30; // ebx
  int v31; // ecx
  int v32; // edx
  int v33; // ebx
  unsigned int v34; // esi
  int v35; // edx
  unsigned int v36; // ecx
  unsigned int v37; // edx
  unsigned int v38; // ecx
  unsigned int v39; // eax
  _DWORD *v40; // ebp
  unsigned int v41; // eax
  unsigned int v42; // edi
  unsigned int v43; // eax
  unsigned int v44; // eax
  unsigned int v45; // edx
  int v46; // eax
  unsigned int v47; // eax
  int v48; // ecx
  char v49; // dl
  int v50; // esi
  int v51; // edx
  unsigned int v52; // eax
  _DWORD *v53; // ecx
  unsigned int i; // eax
  int v55; // edx
  _DWORD *v56; // eax
  int v57; // edx
  unsigned int v58; // [esp+10h] [ebp-100h]
  signed int v59; // [esp+14h] [ebp-FCh]
  int v60; // [esp+18h] [ebp-F8h]
  int *v61; // [esp+1Ch] [ebp-F4h]
  unsigned int *v62; // [esp+1Ch] [ebp-F4h]
  unsigned int v63; // [esp+20h] [ebp-F0h]
  char v64; // [esp+20h] [ebp-F0h]
  int v65; // [esp+24h] [ebp-ECh]
  _DWORD *v66; // [esp+28h] [ebp-E8h]
  signed int v67; // [esp+2Ch] [ebp-E4h]
  int v68; // [esp+30h] [ebp-E0h]
  unsigned int v69; // [esp+34h] [ebp-DCh]
  unsigned int v70; // [esp+38h] [ebp-D8h]
  unsigned int v71; // [esp+3Ch] [ebp-D4h]
  int v72; // [esp+40h] [ebp-D0h]
  int v73; // [esp+44h] [ebp-CCh]
  signed int v74; // [esp+48h] [ebp-C8h]
  _DWORD *v75; // [esp+4Ch] [ebp-C4h]
  unsigned int v76; // [esp+50h] [ebp-C0h]
  int v77; // [esp+54h] [ebp-BCh] BYREF
  _DWORD v78[14]; // [esp+58h] [ebp-B8h] BYREF
  int v79; // [esp+90h] [ebp-80h] BYREF
  int v80; // [esp+94h] [ebp-7Ch] BYREF
  _DWORD v81[15]; // [esp+98h] [ebp-78h]
  _DWORD v82[15]; // [esp+D4h] [ebp-3Ch] BYREF
  int v83; // [esp+118h] [ebp+8h]

  v10 = a1;
  v11 = 0;
  v12 = a2;
  v77 = 0;
  memset(v78, 0, sizeof(v78));
  v79 = 0;
  do
  {
    v13 = *v10++;
    --v12;
    ++v78[v13 - 1];
  }
  while ( v12 );
  if ( v77 == a2 )
  {
    *a6 = 0;
    *a7 = 0;
    return 0;
  }
  v15 = 1;
  v16 = v78;
  v17 = *a7;
  v58 = *a7;
  do
  {
    if ( *v16 )
      break;
    ++v15;
    ++v16;
  }
  while ( v15 <= 0xF );
  v18 = v15;
  v59 = v15;
  if ( v17 < v15 )
  {
    v58 = v15;
    v17 = v15;
  }
  v19 = 15;
  v20 = &v79;
  do
  {
    if ( *v20 )
      break;
    --v19;
    --v20;
  }
  while ( v19 );
  v67 = v19;
  if ( v17 > v19 )
  {
    v58 = v19;
    v17 = v19;
  }
  *a7 = v17;
  v21 = 1 << v15;
  if ( v15 < v19 )
  {
    v22 = &v78[v15 - 1];
    do
    {
      v23 = v21 - *v22;
      if ( v23 < 0 )
        return -3;
      ++v15;
      ++v22;
      v21 = 2 * v23;
    }
    while ( v15 < v19 );
  }
  v63 = v19;
  v24 = v78[v19 - 1];
  v25 = v21 - v24;
  v73 = v25;
  if ( v25 < 0 )
    return -3;
  v81[0] = 0;
  v78[v19 - 1] = v25 + v24;
  v26 = 0;
  v27 = v19 - 1;
  if ( v27 )
  {
    v28 = 0;
    do
    {
      v26 += v78[v28++];
      --v27;
      v81[v28] = v26;
    }
    while ( v27 );
  }
  v29 = a1;
  v30 = 0;
  do
  {
    v31 = *v29++;
    v61 = v29;
    if ( v31 )
    {
      v32 = v81[v31 - 1];
      a10[v32] = v30;
      v25 = v73;
      v81[v31 - 1] = v32 + 1;
      v29 = v61;
    }
    ++v30;
  }
  while ( v30 < a2 );
  v33 = -v17;
  v62 = a10;
  v83 = v81[v63 - 1];
  v70 = 0;
  v80 = 0;
  v60 = -1;
  v82[0] = 0;
  v72 = 0;
  v71 = 0;
  if ( v18 > v67 )
  {
LABEL_66:
    if ( !v25 || v67 == 1 )
      return 0;
    return -5;
  }
  else
  {
    v34 = v69;
    v64 = v18 - 1;
    v66 = &v78[v18 - 1];
    while ( 1 )
    {
      v35 = *v66 - 1;
      v65 = v35;
      if ( *v66 )
        break;
LABEL_64:
      ++v18;
      ++v66;
      v59 = v18;
      ++v64;
      if ( v18 > v67 )
      {
        v25 = v73;
        goto LABEL_66;
      }
    }
    while ( 1 )
    {
      v36 = v33 + v17;
      if ( v18 > (int)(v33 + v17) )
        break;
LABEL_49:
      BYTE1(v68) = v18 - v33;
      if ( v62 < &a10[v83] )
      {
        v34 = *v62;
        if ( *v62 >= a3 )
        {
          v50 = 4 * (v34 - a3);
          v49 = *(_BYTE *)(v50 + a5) + 80;
          v34 = *(_DWORD *)(v50 + a4);
        }
        else
        {
          v49 = v34 < 0x100 ? 0 : 96;
        }
        LOBYTE(v68) = v49;
        ++v62;
      }
      else
      {
        LOBYTE(v68) = -64;
      }
      v51 = 1 << (v18 - v33);
      v52 = v11 >> v33;
      if ( v11 >> v33 < v71 )
      {
        v53 = (_DWORD *)(v72 + 8 * v52);
        do
        {
          v52 += v51;
          *v53 = v68;
          v53[1] = v34;
          v53 += 2 * v51;
        }
        while ( v52 < v71 );
      }
      for ( i = 1 << v64; (i & v11) != 0; i >>= 1 )
        v11 ^= i;
      v55 = v60;
      v11 ^= i;
      v56 = &v81[v60 - 1];
      v70 = v11;
      if ( (v11 & ((1 << v33) - 1)) != *v56 )
      {
        do
        {
          --v55;
          v33 -= v58;
          --v56;
        }
        while ( (v11 & ((1 << v33) - 1)) != *v56 );
        v60 = v55;
      }
      v17 = v58;
      v57 = v65--;
      v18 = v59;
      if ( !v57 )
        goto LABEL_64;
      v35 = v65;
    }
    v76 = v35 + 1;
    while ( 1 )
    {
      v33 += v17;
      ++v60;
      v37 = v67 - v33;
      v74 = v17 + v36;
      if ( v67 - v33 > v17 )
        v37 = v17;
      v38 = v18 - v33;
      v39 = 1 << (v18 - v33);
      if ( v39 > v76 )
      {
        v40 = v66;
        v41 = -1 - v65 + v39;
        if ( v38 < v37 && ++v38 < v37 )
        {
          do
          {
            v42 = v40[1];
            ++v40;
            v43 = 2 * v41;
            if ( v43 <= v42 )
              break;
            v41 = v43 - v42;
            ++v38;
          }
          while ( v38 < v37 );
        }
      }
      v44 = *a9;
      v71 = 1 << v38;
      v45 = *a9 + (1 << v38);
      if ( v45 > 0x5A0 )
        return -4;
      *a9 = v45;
      v46 = a8 + 8 * v44;
      v72 = v46;
      v75 = &v82[v60];
      *v75 = v46;
      v11 = v70;
      if ( v60 )
      {
        LOBYTE(v68) = v38;
        v81[v60 - 1] = v70;
        BYTE1(v68) = v58;
        v47 = v70 >> (v33 - v58);
        v48 = *(v75 - 1);
        v34 = ((v72 - v48) >> 3) - v47;
        *(_DWORD *)(v48 + 8 * v47) = v68;
        *(_DWORD *)(v48 + 8 * v47 + 4) = v34;
      }
      else
      {
        *a6 = v46;
      }
      v36 = v74;
      LOBYTE(v18) = v59;
      if ( v59 <= v74 )
        goto LABEL_49;
      v17 = v58;
      v18 = v59;
    }
  }
}

/* ===== sub_62013500 ===== */
/* 62013500..62013689  393 B */
int __cdecl sub_62013500(
        unsigned int a1,
        unsigned int a2,
        int *a3,
        unsigned int *a4,
        unsigned int *a5,
        _DWORD *a6,
        _DWORD *a7,
        int a8,
        int a9)
{
  unsigned int *v9; // edi
  int v11; // eax
  int v12; // esi
  int v13; // eax
  int v14; // [esp-Ch] [ebp-20h]
  int v15; // [esp-8h] [ebp-1Ch]
  int v16; // [esp-8h] [ebp-1Ch]
  int v17; // [esp-8h] [ebp-1Ch]
  unsigned int v18; // [esp+10h] [ebp-4h] BYREF

  v14 = *(_DWORD *)(a9 + 40);
  v18 = 0;
  v9 = (unsigned int *)(*(int (__cdecl **)(int, int, int))(a9 + 32))(v14, 288, 4);
  if ( !v9 )
    return -4;
  v11 = sub_62013030(a3, a1, 0x101u, (int)dword_620268A0, (int)dword_6202691C, a6, a4, a8, &v18, v9);
  v12 = v11;
  if ( v11 )
  {
    if ( v11 == -3 )
    {
      v17 = *(_DWORD *)(a9 + 40);
      *(_DWORD *)(a9 + 24) = aOversubscribed_1;
      (*(void (__cdecl **)(int, unsigned int *))(a9 + 36))(v17, v9);
      return -3;
    }
    if ( v11 == -4 )
      goto LABEL_20;
LABEL_19:
    *(_DWORD *)(a9 + 24) = aIncompleteLite;
    v12 = -3;
    goto LABEL_20;
  }
  if ( !*a4 )
    goto LABEL_19;
  v13 = sub_62013030(&a3[a1], a2, 0, (int)dword_62026998, (int)dword_62026A10, a7, a5, a8, &v18, v9);
  v12 = v13;
  if ( v13 )
  {
    switch ( v13 )
    {
      case -3:
        v15 = *(_DWORD *)(a9 + 40);
        *(_DWORD *)(a9 + 24) = aOversubscribed_0;
        (*(void (__cdecl **)(int, unsigned int *))(a9 + 36))(v15, v9);
        return -3;
      case -5:
        v16 = *(_DWORD *)(a9 + 40);
        *(_DWORD *)(a9 + 24) = aIncompleteDist;
        (*(void (__cdecl **)(int, unsigned int *))(a9 + 36))(v16, v9);
        return -3;
      case -4:
        goto LABEL_20;
    }
  }
  else if ( *a5 || a1 <= 0x101 )
  {
    (*(void (__cdecl **)(_DWORD, unsigned int *))(a9 + 36))(*(_DWORD *)(a9 + 40), v9);
    return 0;
  }
  *(_DWORD *)(a9 + 24) = aEmptyDistanceT;
  v12 = -3;
LABEL_20:
  (*(void (__cdecl **)(_DWORD, unsigned int *))(a9 + 36))(*(_DWORD *)(a9 + 40), v9);
  return v12;
}

/* ===== sub_62013690 ===== */
/* 62013690..620136BE  46 B */
int __cdecl sub_62013690(_DWORD *a1, _DWORD *a2, _DWORD *a3, _DWORD *a4)
{
  int result; // eax

  *a1 = dword_6202B870;
  *a2 = dword_6202B874;
  result = 0;
  *a3 = dword_6202B878;
  *a4 = dword_6202C878;
  return result;
}

/* ===== sub_620136C0 ===== */
/* 620136C0..620137F2  306 B */
int __cdecl sub_620136C0(_DWORD *a1, _DWORD *a2, int a3)
{
  unsigned int v3; // ebp
  char *v4; // edi
  unsigned int v5; // eax
  unsigned int v6; // ebp
  unsigned int v7; // edx
  int (__cdecl *v8)(_DWORD, char *, unsigned int); // eax
  int v9; // eax
  char *v10; // eax
  char *v11; // ecx
  char *v12; // esi
  unsigned int v13; // ebp
  unsigned int v14; // eax
  unsigned int v15; // edx
  int (__cdecl *v16)(_DWORD, char *, unsigned int); // eax
  int v17; // eax
  char *v18; // edi
  char *v20; // [esp+10h] [ebp-4h]
  char *v21; // [esp+10h] [ebp-4h]

  v3 = a1[13];
  v4 = (char *)a1[12];
  v20 = (char *)a2[3];
  if ( (unsigned int)v4 > v3 )
    v3 = a1[11];
  v5 = a2[4];
  v6 = v3 - (_DWORD)v4;
  if ( v6 > v5 )
    v6 = a2[4];
  if ( v6 && a3 == -5 )
    a3 = 0;
  v7 = v6 + a2[5];
  a2[4] = v5 - v6;
  a2[5] = v7;
  v8 = (int (__cdecl *)(_DWORD, char *, unsigned int))a1[14];
  if ( v8 )
  {
    v9 = v8(a1[15], v4, v6);
    a1[15] = v9;
    a2[12] = v9;
  }
  qmemcpy(v20, v4, v6);
  v10 = &v4[v6];
  v11 = (char *)a1[11];
  v21 = &v20[v6];
  if ( &v4[v6] == v11 )
  {
    v12 = (char *)a1[10];
    if ( (char *)a1[13] == v11 )
      a1[13] = v12;
    v13 = a1[13] - (_DWORD)v12;
    v14 = a2[4];
    if ( v13 > v14 )
      v13 = a2[4];
    if ( v13 && a3 == -5 )
      a3 = 0;
    v15 = v13 + a2[5];
    a2[4] = v14 - v13;
    a2[5] = v15;
    v16 = (int (__cdecl *)(_DWORD, char *, unsigned int))a1[14];
    if ( v16 )
    {
      v17 = v16(a1[15], v12, v13);
      a1[15] = v17;
      a2[12] = v17;
    }
    qmemcpy(v21, v12, 4 * (v13 >> 2));
    v18 = &v21[4 * (v13 >> 2)];
    v21 += v13;
    v10 = &v12[v13];
    qmemcpy(v18, &v12[4 * (v13 >> 2)], v13 & 3);
  }
  a2[3] = v21;
  a1[12] = v10;
  return a3;
}

/* ===== sub_62013800 ===== */
/* 62013800..62013899  153 B */
int __cdecl sub_62013800(char a1, _BYTE *a2)
{
  int v3; // edi
  int v5; // [esp+0h] [ebp-Ch]

  v3 = 0;
  while ( 1 )
  {
    if ( *a2 && (*a2 & 0x50) == 0 )
    {
      sub_62018343(&Stream, (int)aMaketreeCannot, v5);
      exit(1);
    }
    if ( !(v3 % 4) )
      sub_620184FB(asc_6202CAE8, v5);
    sub_620184FB(aUUU, (unsigned __int8)*a2);
    ++v3;
    a2 += 8;
    if ( v3 == 1 << a1 )
      break;
    sub_620184F0(44);
  }
  return puts(Buffer);
}

/* ===== sub_620138A0 ===== */
/* 620138A0..620139BF  287 B */
int sub_620138A0()
{
  int v0; // eax
  int v2; // [esp+0h] [ebp-48h] BYREF
  int v3; // [esp+4h] [ebp-44h] BYREF
  _BYTE *v4; // [esp+8h] [ebp-40h] BYREF
  _BYTE *v5[15]; // [esp+Ch] [ebp-3Ch] BYREF

  v5[9] = sub_620161A0;
  v5[11] = 0;
  v5[10] = sub_620161C0;
  v0 = sub_62013690(&v2, &v3, &v4, v5);
  if ( v0 )
    return sub_62018343(&Stream, (int)aInflateTreesFi, v0);
  puts(aInffixedHTable);
  puts(aGeneratedAutom);
  puts(asc_6202CC38);
  puts(Buffer);
  puts(aWarningThisFil);
  puts(aPartOfTheImple);
  puts(aSubjectToChang);
  puts(asc_6202CC38);
  puts(Buffer);
  sub_620184FB("local uInt fixed_bl = %d;\n", v2);
  sub_620184FB("local uInt fixed_bd = %d;\n", v3);
  sub_620184FB(aLocalInflateHu);
  sub_62013800(v2, v4);
  puts(asc_6202CB14);
  sub_620184FB(aLocalInflateHu_0);
  sub_62013800(v3, v5[0]);
  return puts(asc_6202CB14);
}

/* ===== sub_620139C0 ===== */
/* 620139C0..620139CE  14 B */
int __cdecl sub_620139C0(int a1)
{
  return sub_620139D0(a1);
}

/* ===== sub_620139D0 ===== */
/* 620139D0..620139FB  43 B */
int __cdecl sub_620139D0(int a1)
{
  int v2; // [esp+0h] [ebp-4h]

  HIBYTE(v2) = a1;
  LOBYTE(v2) = HIBYTE(a1);
  BYTE1(v2) = BYTE2(a1);
  BYTE2(v2) = BYTE1(a1);
  return v2;
}

/* ===== sub_62013A00 ===== */
/* 62013A00..62013A6C  108 B */
int __cdecl sub_62013A00(int a1)
{
  nullsub_3();
  *(_DWORD *)(a1 + 2832) = a1 + 140;
  *(_DWORD *)(a1 + 2856) = a1 + 2676;
  *(_DWORD *)(a1 + 2840) = &off_6202CCC8;
  *(_DWORD *)(a1 + 2844) = a1 + 2432;
  *(_DWORD *)(a1 + 2852) = &off_6202CCE0;
  *(_DWORD *)(a1 + 2864) = &dword_6202CCF8;
  *(_WORD *)(a1 + 5808) = 0;
  *(_DWORD *)(a1 + 5812) = 0;
  *(_DWORD *)(a1 + 5804) = 8;
  return sub_62013A80(a1);
}

/* ===== nullsub_3 ===== */
/* 62013A70..62013A71  1 B */
void nullsub_3()
{
  ;
}

/* ===== sub_62013A80 ===== */
/* 62013A80..62013AE6  102 B */
_WORD *__cdecl sub_62013A80(int a1)
{
  int v1; // ecx
  _WORD *v2; // eax
  _WORD *v3; // eax
  int v4; // ecx
  _WORD *result; // eax
  int v6; // ecx

  v1 = 286;
  v2 = (_WORD *)(a1 + 140);
  do
  {
    *v2 = 0;
    v2 += 2;
    --v1;
  }
  while ( v1 );
  v3 = (_WORD *)(a1 + 2432);
  v4 = 30;
  do
  {
    *v3 = 0;
    v3 += 2;
    --v4;
  }
  while ( v4 );
  result = (_WORD *)(a1 + 2676);
  v6 = 19;
  do
  {
    *result = 0;
    result += 2;
    --v6;
  }
  while ( v6 );
  *(_DWORD *)(a1 + 5796) = 0;
  *(_DWORD *)(a1 + 5792) = 0;
  *(_DWORD *)(a1 + 5800) = 0;
  *(_DWORD *)(a1 + 5784) = 0;
  *(_WORD *)(a1 + 1164) = 1;
  return result;
}

/* ===== sub_62013AF0 ===== */
/* 62013AF0..62013B8D  157 B */
int __cdecl sub_62013AF0(int a1, int a2, int a3, int a4)
{
  int v4; // ecx
  int v5; // esi
  int v6; // ecx
  int v7; // edi
  int v8; // esi
  int v9; // esi

  v4 = *(_DWORD *)(a1 + 5812);
  if ( v4 <= 13 )
  {
    *(_WORD *)(a1 + 5808) |= a4 << v4;
    *(_DWORD *)(a1 + 5812) = v4 + 3;
  }
  else
  {
    v5 = a4 << v4;
    v6 = *(_DWORD *)(a1 + 8);
    *(_WORD *)(a1 + 5808) |= v5;
    *(_BYTE *)(v6 + *(_DWORD *)(a1 + 20)) = *(_BYTE *)(a1 + 5808);
    v7 = *(_DWORD *)(a1 + 8);
    LOBYTE(v6) = *(_BYTE *)(a1 + 5809);
    v8 = *(_DWORD *)(a1 + 20) + 1;
    *(_DWORD *)(a1 + 20) = v8;
    *(_BYTE *)(v7 + v8) = v6;
    v9 = *(_DWORD *)(a1 + 5812);
    ++*(_DWORD *)(a1 + 20);
    *(_DWORD *)(a1 + 5812) = v9 - 13;
    *(_WORD *)(a1 + 5808) = (unsigned __int16)a4 >> (16 - v9);
  }
  return sub_620155A0(a1, a2, a3, 1);
}

/* ===== sub_62013B90 ===== */
/* 62013B90..62013DE5  597 B */
int __cdecl sub_62013B90(int a1)
{
  int v1; // ecx
  int v2; // edx
  int v3; // eax
  int v4; // ecx
  int v5; // edx
  int v6; // ecx
  int v7; // eax
  int v8; // ecx
  int v9; // ecx
  int v10; // ebx
  int v11; // edi
  int v12; // edi
  int result; // eax
  int v14; // ecx
  int v15; // edx
  int v16; // eax
  int v17; // ecx
  int v18; // edx
  int v19; // ecx
  int v20; // eax
  int v21; // ecx
  int v22; // ecx
  int v23; // ebx
  int v24; // edi
  int v25; // edi

  v1 = *(_DWORD *)(a1 + 5812);
  if ( v1 <= 13 )
  {
    *(_WORD *)(a1 + 5808) |= 2 << v1;
    *(_DWORD *)(a1 + 5812) = v1 + 3;
  }
  else
  {
    v2 = *(_DWORD *)(a1 + 20);
    v3 = 2 << v1;
    v4 = *(_DWORD *)(a1 + 8);
    *(_WORD *)(a1 + 5808) |= v3;
    *(_BYTE *)(v4 + v2) = *(_BYTE *)(a1 + 5808);
    v5 = *(_DWORD *)(a1 + 8);
    v6 = *(_DWORD *)(a1 + 20) + 1;
    *(_DWORD *)(a1 + 20) = v6;
    *(_BYTE *)(v5 + v6) = *(_BYTE *)(a1 + 5809);
    ++*(_DWORD *)(a1 + 20);
    v7 = *(_DWORD *)(a1 + 5812);
    *(_DWORD *)(a1 + 5812) = v7 - 13;
    *(_WORD *)(a1 + 5808) = 2u >> (16 - v7);
  }
  v8 = *(_DWORD *)(a1 + 5812);
  if ( v8 <= 9 )
  {
    *(_WORD *)(a1 + 5808) |= 458752 << v8;
    *(_DWORD *)(a1 + 5812) = v8 + 7;
  }
  else
  {
    v9 = *(_DWORD *)(a1 + 8);
    *(_WORD *)(a1 + 5808) = *(_WORD *)(a1 + 5808);
    *(_BYTE *)(v9 + *(_DWORD *)(a1 + 20)) = *(_BYTE *)(a1 + 5808);
    v10 = *(_DWORD *)(a1 + 8);
    LOBYTE(v9) = *(_BYTE *)(a1 + 5809);
    v11 = *(_DWORD *)(a1 + 20) + 1;
    *(_DWORD *)(a1 + 20) = v11;
    *(_BYTE *)(v10 + v11) = v9;
    v12 = *(_DWORD *)(a1 + 5812);
    ++*(_DWORD *)(a1 + 20);
    *(_DWORD *)(a1 + 5812) = v12 - 9;
    *(_WORD *)(a1 + 5808) = 0;
  }
  result = sub_62015490(a1);
  v14 = *(_DWORD *)(a1 + 5812);
  if ( *(_DWORD *)(a1 + 5804) - v14 + 11 < 9 )
  {
    if ( v14 <= 13 )
    {
      *(_WORD *)(a1 + 5808) |= 2 << v14;
      *(_DWORD *)(a1 + 5812) = v14 + 3;
    }
    else
    {
      v15 = *(_DWORD *)(a1 + 20);
      v16 = 2 << v14;
      v17 = *(_DWORD *)(a1 + 8);
      *(_WORD *)(a1 + 5808) |= v16;
      *(_BYTE *)(v17 + v15) = *(_BYTE *)(a1 + 5808);
      v18 = *(_DWORD *)(a1 + 8);
      v19 = *(_DWORD *)(a1 + 20) + 1;
      *(_DWORD *)(a1 + 20) = v19;
      *(_BYTE *)(v18 + v19) = *(_BYTE *)(a1 + 5809);
      ++*(_DWORD *)(a1 + 20);
      v20 = *(_DWORD *)(a1 + 5812);
      *(_DWORD *)(a1 + 5812) = v20 - 13;
      *(_WORD *)(a1 + 5808) = 2u >> (16 - v20);
    }
    v21 = *(_DWORD *)(a1 + 5812);
    if ( v21 <= 9 )
    {
      *(_WORD *)(a1 + 5808) |= 458752 << v21;
      *(_DWORD *)(a1 + 5812) = v21 + 7;
    }
    else
    {
      v22 = *(_DWORD *)(a1 + 8);
      *(_WORD *)(a1 + 5808) = *(_WORD *)(a1 + 5808);
      *(_BYTE *)(v22 + *(_DWORD *)(a1 + 20)) = *(_BYTE *)(a1 + 5808);
      v23 = *(_DWORD *)(a1 + 8);
      LOBYTE(v22) = *(_BYTE *)(a1 + 5809);
      v24 = *(_DWORD *)(a1 + 20) + 1;
      *(_DWORD *)(a1 + 20) = v24;
      *(_BYTE *)(v23 + v24) = v22;
      v25 = *(_DWORD *)(a1 + 5812);
      ++*(_DWORD *)(a1 + 20);
      *(_DWORD *)(a1 + 5812) = v25 - 9;
      *(_WORD *)(a1 + 5808) = 0;
    }
    result = sub_62015490(a1);
  }
  *(_DWORD *)(a1 + 5804) = 7;
  return result;
}

/* ===== sub_62013DF0 ===== */
/* 62013DF0..62013FDE  494 B */
_WORD *__cdecl sub_62013DF0(int a1, int a2, int a3, int a4)
{
  int v4; // eax
  unsigned int v5; // edx
  unsigned int v6; // ecx
  int v7; // edi
  bool v8; // zf
  int v9; // ecx
  int v10; // eax
  int v11; // edx
  int v12; // ecx
  int v13; // ebx
  int v14; // edx
  int v15; // edx
  int v16; // edx
  int v17; // ebp
  int v18; // ebp
  int v19; // ebx
  int v20; // ebx
  _WORD *result; // eax

  v4 = 0;
  if ( *(int *)(a1 + 124) <= 0 )
  {
    v6 = a3 + 5;
LABEL_7:
    v5 = v6;
    goto LABEL_8;
  }
  if ( *(_BYTE *)(a1 + 28) == 2 )
    sub_620153F0(a1);
  sub_62013FE0(a1, a1 + 2832);
  sub_62013FE0(a1, a1 + 2844);
  v4 = sub_620145B0(a1);
  v5 = (unsigned int)(*(_DWORD *)(a1 + 5792) + 10) >> 3;
  v6 = (unsigned int)(*(_DWORD *)(a1 + 5796) + 10) >> 3;
  if ( v6 <= v5 )
    goto LABEL_7;
LABEL_8:
  if ( a3 + 4 <= v5 && a2 )
  {
    v7 = a4;
    sub_62013AF0(a1, a2, a3, a4);
  }
  else
  {
    v8 = v6 == v5;
    v9 = *(_DWORD *)(a1 + 5812);
    if ( v8 )
    {
      v7 = a4;
      v10 = a4 + 2;
      if ( v9 <= 13 )
      {
        *(_WORD *)(a1 + 5808) |= v10 << v9;
        *(_DWORD *)(a1 + 5812) = v9 + 3;
      }
      else
      {
        v11 = v10 << v9;
        v12 = *(_DWORD *)(a1 + 8);
        *(_WORD *)(a1 + 5808) |= v11;
        *(_BYTE *)(v12 + *(_DWORD *)(a1 + 20)) = *(_BYTE *)(a1 + 5808);
        v13 = *(_DWORD *)(a1 + 8);
        v14 = *(_DWORD *)(a1 + 20) + 1;
        *(_DWORD *)(a1 + 20) = v14;
        *(_BYTE *)(v13 + v14) = *(_BYTE *)(a1 + 5809);
        v15 = *(_DWORD *)(a1 + 5812);
        ++*(_DWORD *)(a1 + 20);
        *(_DWORD *)(a1 + 5812) = v15 - 13;
        *(_WORD *)(a1 + 5808) = (unsigned __int16)v10 >> (16 - v15);
      }
      sub_62014FB0(a1, dword_62026BD4, dword_62027054);
    }
    else
    {
      v7 = a4;
      v16 = a4 + 4;
      if ( v9 <= 13 )
      {
        *(_WORD *)(a1 + 5808) |= v16 << v9;
        *(_DWORD *)(a1 + 5812) = v9 + 3;
      }
      else
      {
        v17 = *(_DWORD *)(a1 + 8);
        *(_WORD *)(a1 + 5808) |= v16 << v9;
        *(_BYTE *)(*(_DWORD *)(a1 + 20) + v17) = *(_BYTE *)(a1 + 5808);
        v18 = *(_DWORD *)(a1 + 8);
        v19 = *(_DWORD *)(a1 + 20) + 1;
        *(_DWORD *)(a1 + 20) = v19;
        *(_BYTE *)(v19 + v18) = *(_BYTE *)(a1 + 5809);
        v20 = *(_DWORD *)(a1 + 5812);
        ++*(_DWORD *)(a1 + 20);
        *(_DWORD *)(a1 + 5812) = v20 - 13;
        *(_WORD *)(a1 + 5808) = (unsigned __int16)v16 >> (16 - v20);
      }
      sub_62014710(a1, *(_DWORD *)(a1 + 2836) + 1, *(_DWORD *)(a1 + 2848) + 1, v4 + 1);
      sub_62014FB0(a1, a1 + 140, a1 + 2432);
    }
  }
  result = sub_62013A80(a1);
  if ( v7 )
    return (_WORD *)sub_62015520(a1);
  return result;
}

/* ===== sub_62013FE0 ===== */
/* 62013FE0..62014213  563 B */
int __cdecl sub_62013FE0(_DWORD *a1, _DWORD *a2)
{
  _WORD *v3; // edi
  int *v4; // eax
  int v5; // ebp
  int v6; // ebx
  int v7; // ecx
  int v8; // eax
  _WORD *v9; // edx
  int v10; // ecx
  int v11; // ecx
  int v12; // eax
  int v13; // ecx
  int i; // ebx
  int v15; // eax
  int v16; // ebx
  int v17; // ebp
  int v18; // edx
  int v19; // ecx
  char v20; // al
  int v21; // ecx
  int v22; // edx
  int v24; // [esp+10h] [ebp-8h]
  int v25; // [esp+14h] [ebp-4h]
  _WORD *v26; // [esp+1Ch] [ebp+4h]

  v3 = (_WORD *)*a2;
  v4 = (int *)a2[2];
  v5 = -1;
  v6 = *v4;
  v7 = v4[3];
  v8 = 0;
  v25 = v7;
  v24 = -1;
  a1[1298] = 0;
  a1[1299] = 573;
  if ( v7 > 0 )
  {
    v9 = v3;
    do
    {
      if ( *v9 )
      {
        v24 = v8;
        v10 = a1[1298] + 1;
        v5 = v8;
        a1[1298] = v10;
        a1[v10 + 725] = v8;
        *((_BYTE *)a1 + v8 + 5200) = 0;
      }
      else
      {
        v9[1] = 0;
      }
      ++v8;
      v9 += 2;
    }
    while ( v8 < v25 );
  }
  v11 = a1[1298];
  if ( v11 < 2 )
  {
    do
    {
      if ( v5 >= 2 )
        v12 = 0;
      else
        v12 = ++v5;
      v13 = v11 + 1;
      a1[1298] = v13;
      a1[v13 + 725] = v12;
      v3[2 * v12] = 1;
      *((_BYTE *)a1 + v12 + 5200) = 0;
      --a1[1448];
      if ( v6 )
        a1[1449] -= *(unsigned __int16 *)(v6 + 4 * v12 + 2);
      v11 = a1[1298];
    }
    while ( v11 < 2 );
    v24 = v5;
  }
  a2[1] = v5;
  for ( i = a1[1298] / 2; i >= 1; --i )
    sub_62014220(a1, v3, i);
  v26 = &v3[2 * v25];
  do
  {
    v15 = a1[1298];
    v16 = a1[726];
    a1[726] = a1[v15 + 725];
    a1[1298] = v15 - 1;
    sub_62014220(a1, v3, 1);
    v17 = a1[726];
    v18 = a1[1299] - 1;
    a1[1299] = v18;
    a1[v18 + 725] = v16;
    v19 = a1[1299] - 1;
    a1[1299] = v19;
    a1[v19 + 725] = v17;
    *v26 = v3[2 * v16] + v3[2 * v17];
    if ( *((_BYTE *)a1 + v16 + 5200) < *((_BYTE *)a1 + v17 + 5200) )
      v20 = *((_BYTE *)a1 + v17 + 5200);
    else
      v20 = *((_BYTE *)a1 + v16 + 5200);
    *((_BYTE *)a1 + v25 + 5200) = v20 + 1;
    v3[2 * v17 + 1] = v25;
    v3[2 * v16 + 1] = v25;
    a1[726] = v25++;
    v26 += 2;
    sub_62014220(a1, v3, 1);
  }
  while ( (int)a1[1298] >= 2 );
  v21 = a1[726];
  v22 = a1[1299] - 1;
  a1[1299] = v22;
  a1[v22 + 725] = v21;
  sub_62014300(a1, a2);
  return sub_62014530(v3, v24, a1 + 717);
}

/* ===== sub_62014220 ===== */
/* 62014220..620142F1  209 B */
int __cdecl sub_62014220(int a1, int a2, int a3)
{
  int result; // eax
  int v4; // edx
  int v5; // ebp
  int v6; // ecx
  bool v7; // cc
  int v8; // esi
  int v9; // ebp
  unsigned __int16 v10; // dx
  unsigned __int16 v11; // bx
  int v12; // esi
  unsigned __int16 v13; // dx
  unsigned __int16 v14; // bx
  int v15; // edx
  int v16; // edx
  int v17; // [esp+14h] [ebp+4h]

  result = a1;
  v4 = *(_DWORD *)(a1 + 5192);
  v5 = *(_DWORD *)(a1 + 4 * a3 + 2900);
  v6 = 2 * a3;
  v7 = 2 * a3 < v4;
  v17 = v5;
  if ( 2 * a3 > v4 )
  {
    *(_DWORD *)(result + 4 * a3 + 2900) = v5;
  }
  else
  {
    while ( 1 )
    {
      if ( v7 )
      {
        v8 = *(_DWORD *)(result + 4 * v6 + 2904);
        v9 = *(_DWORD *)(result + 4 * v6 + 2900);
        v10 = *(_WORD *)(a2 + 4 * v8);
        v11 = *(_WORD *)(a2 + 4 * v9);
        if ( v10 < v11 || v10 == v11 && *(_BYTE *)(v8 + result + 5200) <= *(_BYTE *)(result + v9 + 5200) )
          ++v6;
        v5 = v17;
      }
      v12 = *(_DWORD *)(result + 4 * v6 + 2900);
      v13 = *(_WORD *)(a2 + 4 * v5);
      v14 = *(_WORD *)(a2 + 4 * v12);
      if ( v13 < v14 )
      {
LABEL_12:
        *(_DWORD *)(result + 4 * a3 + 2900) = v5;
        return result;
      }
      if ( v13 == v14 && *(_BYTE *)(result + v5 + 5200) <= *(_BYTE *)(v12 + result + 5200) )
        break;
      v15 = a3;
      a3 = v6;
      v6 *= 2;
      *(_DWORD *)(result + 4 * v15 + 2900) = v12;
      v16 = *(_DWORD *)(result + 5192);
      v7 = v6 < v16;
      if ( v6 > v16 )
        goto LABEL_12;
    }
    *(_DWORD *)(result + 4 * a3 + 2900) = v5;
  }
  return result;
}

/* ===== sub_62014300 ===== */
/* 62014300..62014521  545 B */
__int16 __cdecl sub_62014300(_DWORD *a1, int *a2)
{
  int v2; // ebx
  int *v3; // eax
  int v4; // ebp
  int v6; // eax
  int v7; // esi
  int v8; // eax
  int v9; // esi
  int v10; // ecx
  int v11; // eax
  int v12; // edi
  int v13; // esi
  bool v14; // zf
  int v15; // edi
  _WORD *i; // ecx
  int v17; // edi
  _WORD *v18; // ebp
  int v19; // ebp
  int v20; // ecx
  _WORD *v21; // esi
  int v22; // eax
  int v24; // [esp+10h] [ebp-1Ch]
  int v25; // [esp+14h] [ebp-18h]
  int v26; // [esp+18h] [ebp-14h]
  _WORD *v27; // [esp+18h] [ebp-14h]
  int v28; // [esp+1Ch] [ebp-10h]
  int v29; // [esp+20h] [ebp-Ch]
  int v30; // [esp+24h] [ebp-8h]
  int v31; // [esp+28h] [ebp-4h]
  int *v32; // [esp+30h] [ebp+4h]
  int v33; // [esp+30h] [ebp+4h]
  int v34; // [esp+34h] [ebp+8h]

  v2 = *a2;
  v3 = (int *)a2[2];
  v28 = a2[1];
  v4 = v3[4];
  v25 = *v3;
  v30 = v3[1];
  v29 = v3[2];
  v24 = 0;
  memset(a1 + 717, 0, 0x20u);
  v6 = a1[1299];
  v31 = v4;
  *(_WORD *)(v2 + 4 * a1[v6 + 725] + 2) = 0;
  v7 = a1[1299] + 1;
  if ( v7 < 573 )
  {
    v32 = &a1[v7 + 725];
    v8 = 573 - v7;
    v9 = 573;
    v26 = v8;
    v34 = 573;
    do
    {
      v10 = *v32;
      v11 = *(unsigned __int16 *)(v2 + 4 * *(unsigned __int16 *)(v2 + 4 * *v32 + 2) + 2) + 1;
      if ( v11 > v4 )
      {
        v11 = v4;
        ++v24;
      }
      *(_WORD *)(v2 + 4 * v10 + 2) = v11;
      if ( v10 <= v28 )
      {
        ++*((_WORD *)a1 + v11 + 1434);
        v12 = 0;
        if ( v10 >= v29 )
          v12 = *(_DWORD *)(v30 + 4 * (v10 - v29));
        v13 = *(unsigned __int16 *)(v2 + 4 * v10);
        a1[1448] += v13 * (v12 + v11);
        if ( v25 )
        {
          v4 = v31;
          a1[1449] += v13 * (v12 + *(unsigned __int16 *)(v25 + 4 * v10 + 2));
        }
        v9 = 573;
      }
      LOWORD(v6) = v26 - 1;
      v14 = v26 == 1;
      ++v32;
      --v26;
    }
    while ( !v14 );
    v15 = v24;
    if ( v24 )
    {
      do
      {
        v6 = v4 - 1;
        for ( i = (_WORD *)a1 + v4 + 1433; !*i; --v6 )
          --i;
        --*((_WORD *)a1 + v6 + 1434);
        *((_WORD *)a1 + v6 + 1435) += 2;
        --*((_WORD *)a1 + v4 + 1434);
        v15 -= 2;
      }
      while ( v15 > 0 );
      v17 = v4;
      if ( v4 )
      {
        v18 = (_WORD *)a1 + v4 + 1434;
        v27 = v18;
        do
        {
          v6 = (unsigned __int16)*v18;
          v33 = v6;
          if ( *v18 )
          {
            v19 = (int)&a1[v9 + 725];
            do
            {
              v20 = *(_DWORD *)(v19 - 4);
              v19 -= 4;
              --v34;
              if ( v20 <= v28 )
              {
                v21 = (_WORD *)(v2 + 4 * v20 + 2);
                HIWORD(v22) = 0;
                if ( (unsigned __int16)*v21 != v17 )
                {
                  LOWORD(v22) = *v21;
                  a1[1448] += *(unsigned __int16 *)(v2 + 4 * v20) * (v17 - v22);
                  *v21 = v17;
                }
                v6 = --v33;
              }
            }
            while ( v6 );
            v9 = v34;
          }
          --v17;
          v18 = --v27;
        }
        while ( v17 );
      }
    }
  }
  return v6;
}

/* ===== sub_62014530 ===== */
/* 62014530..620145A3  115 B */
int __cdecl sub_62014530(_WORD *a1, int a2, int a3)
{
  __int16 v3; // ax
  _BYTE *v4; // ecx
  int v5; // esi
  __int16 v6; // di
  int result; // eax
  int v9; // edi
  int v10; // ecx
  unsigned __int16 v11; // dx
  _BYTE v13[30]; // [esp+Ah] [ebp-1Eh] BYREF

  v3 = 0;
  v4 = v13;
  v5 = 15;
  do
  {
    v6 = *(_WORD *)&v4[a3 - (_DWORD)v13];
    v4 += 2;
    v3 = 2 * (v3 + v6);
    --v5;
    *((_WORD *)v4 - 1) = v3;
  }
  while ( v5 );
  result = a2;
  if ( a2 >= 0 )
  {
    v9 = a2 + 1;
    do
    {
      v10 = (unsigned __int16)a1[1];
      if ( (_WORD)v10 )
      {
        v11 = *(_WORD *)&v13[2 * v10 - 2];
        *(_WORD *)&v13[2 * v10 - 2] = v11 + 1;
        result = sub_62015470(v11, v10);
        *a1 = result;
      }
      a1 += 2;
      --v9;
    }
    while ( v9 );
  }
  return result;
}

/* ===== sub_620145B0 ===== */
/* 620145B0..6201461F  111 B */
int __cdecl sub_620145B0(_DWORD *a1)
{
  int result; // eax

  sub_62014620(a1, a1 + 35, a1[709]);
  sub_62014620(a1, a1 + 608, a1[712]);
  sub_62013FE0(a1, a1 + 714);
  for ( result = 18; result >= 3; --result )
  {
    if ( HIWORD(a1[(unsigned __int8)byte_62026BC0[result] + 669]) )
      break;
  }
  a1[1448] += 3 * result + 17;
  return result;
}

/* ===== sub_62014620 ===== */
/* 62014620..62014707  231 B */
int __cdecl sub_62014620(_WORD *a1, int a2, int a3)
{
  int result; // eax
  int v4; // ecx
  int v5; // edi
  int v6; // edx
  int v7; // esi
  unsigned __int16 *v8; // ebp
  int v9; // eax
  int v10; // [esp+Ch] [ebp-4h]
  int v11; // [esp+18h] [ebp+8h]

  result = a2;
  v4 = *(unsigned __int16 *)(a2 + 2);
  v5 = 0;
  v10 = -1;
  v6 = 7;
  v7 = 4;
  if ( !(_WORD)v4 )
  {
    v6 = 138;
    v7 = 3;
  }
  *(_WORD *)(a2 + 4 * a3 + 6) = -1;
  if ( a3 >= 0 )
  {
    v11 = a3 + 1;
    v8 = (unsigned __int16 *)(result + 6);
    do
    {
      v9 = v4;
      v4 = *v8;
      if ( ++v5 >= v6 || v9 != v4 )
      {
        if ( v5 >= v7 )
        {
          if ( v9 )
          {
            if ( v9 != v10 )
              ++a1[2 * v9 + 1338];
            ++a1[1370];
          }
          else if ( v5 > 10 )
          {
            ++a1[1374];
          }
          else
          {
            ++a1[1372];
          }
        }
        else
        {
          a1[2 * v9 + 1338] += v5;
        }
        v5 = 0;
        v10 = v9;
        if ( v4 )
        {
          if ( v9 == v4 )
          {
            v6 = 6;
            v7 = 3;
          }
          else
          {
            v6 = 7;
            v7 = 4;
          }
        }
        else
        {
          v6 = 138;
          v7 = 3;
        }
      }
      v8 += 2;
      result = --v11;
    }
    while ( v11 );
  }
  return result;
}

/* ===== sub_62014710 ===== */
/* 62014710..62014975  613 B */
int __cdecl sub_62014710(int a1, int a2, int a3, int a4)
{
  int v4; // ecx
  int v5; // edx
  int v6; // ecx
  int v7; // edi
  int v8; // ecx
  int v9; // edx
  int v10; // ecx
  int v11; // edx
  int v12; // ecx
  int v13; // edi
  int v14; // ecx
  int v15; // edx
  int v16; // ecx
  int v17; // eax
  int v18; // edx
  int v19; // ecx
  int v20; // edi
  int v21; // edx
  int v22; // edx
  int i; // edi
  int v24; // ecx
  unsigned __int16 v25; // ax
  int v26; // edx
  int v27; // ecx
  int v28; // ebx
  int v29; // edx
  int v30; // edx

  v4 = *(_DWORD *)(a1 + 5812);
  if ( v4 <= 11 )
  {
    *(_WORD *)(a1 + 5808) |= (a2 - 257) << v4;
    *(_DWORD *)(a1 + 5812) = v4 + 5;
  }
  else
  {
    v5 = (a2 - 257) << v4;
    v6 = *(_DWORD *)(a1 + 20);
    *(_WORD *)(a1 + 5808) |= v5;
    *(_BYTE *)(v6 + *(_DWORD *)(a1 + 8)) = *(_BYTE *)(a1 + 5808);
    v7 = *(_DWORD *)(a1 + 8);
    LOBYTE(v5) = *(_BYTE *)(a1 + 5809);
    v8 = *(_DWORD *)(a1 + 20) + 1;
    *(_DWORD *)(a1 + 20) = v8;
    *(_BYTE *)(v8 + v7) = v5;
    v9 = *(_DWORD *)(a1 + 5812);
    ++*(_DWORD *)(a1 + 20);
    *(_DWORD *)(a1 + 5812) = v9 - 11;
    *(_WORD *)(a1 + 5808) = (unsigned __int16)(a2 - 257) >> (16 - v9);
  }
  v10 = *(_DWORD *)(a1 + 5812);
  if ( v10 <= 11 )
  {
    *(_WORD *)(a1 + 5808) |= (a3 - 1) << v10;
    *(_DWORD *)(a1 + 5812) = v10 + 5;
  }
  else
  {
    v11 = (a3 - 1) << v10;
    v12 = *(_DWORD *)(a1 + 20);
    *(_WORD *)(a1 + 5808) |= v11;
    *(_BYTE *)(v12 + *(_DWORD *)(a1 + 8)) = *(_BYTE *)(a1 + 5808);
    v13 = *(_DWORD *)(a1 + 8);
    LOBYTE(v11) = *(_BYTE *)(a1 + 5809);
    v14 = *(_DWORD *)(a1 + 20) + 1;
    *(_DWORD *)(a1 + 20) = v14;
    *(_BYTE *)(v14 + v13) = v11;
    v15 = *(_DWORD *)(a1 + 5812);
    ++*(_DWORD *)(a1 + 20);
    *(_DWORD *)(a1 + 5812) = v15 - 11;
    *(_WORD *)(a1 + 5808) = (unsigned __int16)(a3 - 1) >> (16 - v15);
  }
  v16 = *(_DWORD *)(a1 + 5812);
  v17 = a4 - 4;
  if ( v16 <= 12 )
  {
    *(_WORD *)(a1 + 5808) |= v17 << v16;
    *(_DWORD *)(a1 + 5812) = v16 + 4;
  }
  else
  {
    v18 = v17 << v16;
    v19 = *(_DWORD *)(a1 + 20);
    *(_WORD *)(a1 + 5808) |= v18;
    *(_BYTE *)(v19 + *(_DWORD *)(a1 + 8)) = *(_BYTE *)(a1 + 5808);
    v20 = *(_DWORD *)(a1 + 8);
    v21 = *(_DWORD *)(a1 + 20) + 1;
    *(_DWORD *)(a1 + 20) = v21;
    *(_BYTE *)(v21 + v20) = *(_BYTE *)(a1 + 5809);
    v22 = *(_DWORD *)(a1 + 5812);
    ++*(_DWORD *)(a1 + 20);
    *(_DWORD *)(a1 + 5812) = v22 - 12;
    *(_WORD *)(a1 + 5808) = (unsigned __int16)v17 >> (16 - v22);
  }
  for ( i = 0; i < a4; ++i )
  {
    v24 = *(_DWORD *)(a1 + 5812);
    if ( v24 <= 13 )
    {
      *(_WORD *)(a1 + 5808) |= *(_WORD *)(a1 + 4 * (unsigned __int8)byte_62026BC0[i] + 2678) << v24;
      *(_DWORD *)(a1 + 5812) = v24 + 3;
    }
    else
    {
      v25 = *(_WORD *)(a1 + 4 * (unsigned __int8)byte_62026BC0[i] + 2678);
      v26 = v25 << v24;
      v27 = *(_DWORD *)(a1 + 20);
      *(_WORD *)(a1 + 5808) |= v26;
      *(_BYTE *)(v27 + *(_DWORD *)(a1 + 8)) = *(_BYTE *)(a1 + 5808);
      v28 = *(_DWORD *)(a1 + 8);
      v29 = *(_DWORD *)(a1 + 20) + 1;
      *(_DWORD *)(a1 + 20) = v29;
      *(_BYTE *)(v29 + v28) = *(_BYTE *)(a1 + 5809);
      v30 = *(_DWORD *)(a1 + 5812);
      ++*(_DWORD *)(a1 + 20);
      *(_DWORD *)(a1 + 5812) = v30 - 13;
      *(_WORD *)(a1 + 5808) = v25 >> (16 - v30);
    }
  }
  sub_62014980(a1, a1 + 140, a2 - 1);
  return sub_62014980(a1, a1 + 2432, a3 - 1);
}

/* ===== sub_62014980 ===== */
/* 62014980..62014EF5  1397 B */
int __cdecl sub_62014980(int a1, unsigned int a2, int a3)
{
  __int64 v3; // rax
  int v4; // ebx
  int v5; // ecx
  int v6; // esi
  int v7; // edi
  int v8; // ebp
  int v9; // ecx
  int v10; // esi
  int v11; // edi
  int v12; // ecx
  int v13; // ebx
  int v14; // edi
  int v15; // edi
  int v16; // ecx
  int v17; // esi
  int v18; // edi
  int v19; // ecx
  int v20; // ebx
  int v21; // edi
  int v22; // edi
  int v23; // ecx
  int v24; // esi
  int v25; // edi
  int v26; // ecx
  int v27; // ebx
  int v28; // edi
  int v29; // edi
  int v30; // ecx
  int v31; // esi
  int v32; // ecx
  int v33; // edi
  int v34; // esi
  int v35; // esi
  int v36; // ecx
  int v37; // ecx
  int v38; // esi
  int v39; // edi
  int v40; // ecx
  int v41; // ebx
  int v42; // edi
  int v43; // edi
  int v44; // ecx
  int v45; // esi
  int v46; // ecx
  int v47; // edi
  int v48; // esi
  int v49; // esi
  int v50; // ecx
  int v51; // esi
  int v52; // edi
  int v53; // ecx
  int v54; // ebx
  int v55; // edi
  int v56; // edi
  int v57; // ecx
  int v58; // esi
  int v59; // ecx
  int v60; // edi
  int v61; // esi
  int v62; // esi
  bool v63; // zf
  int v65; // [esp+Ch] [ebp-8h]
  int v66; // [esp+10h] [ebp-4h]
  int v67; // [esp+18h] [ebp+4h]
  int v68; // [esp+1Ch] [ebp+8h]
  unsigned __int16 *v69; // [esp+20h] [ebp+Ch]

  v3 = a2;
  v4 = *(unsigned __int16 *)(a2 + 2);
  v65 = -1;
  v5 = 7;
  v6 = 4;
  if ( !(_WORD)v4 )
  {
    v5 = 138;
    v6 = 3;
  }
  if ( a3 >= 0 )
  {
    v7 = a3 + 1;
    v69 = (unsigned __int16 *)(a2 + 6);
    LODWORD(v3) = a1;
    v66 = v7;
    do
    {
      v8 = v4;
      ++HIDWORD(v3);
      v4 = *v69;
      v67 = v4;
      v68 = HIDWORD(v3);
      if ( SHIDWORD(v3) < v5 && v8 == v4 )
        goto LABEL_44;
      if ( SHIDWORD(v3) < v6 )
      {
        do
        {
          v9 = *(_DWORD *)(v3 + 5812);
          v10 = *(unsigned __int16 *)(v3 + 4 * v8 + 2678);
          if ( v9 <= 16 - (unsigned __int16)v10 )
          {
            *(_WORD *)(v3 + 5808) |= *(_WORD *)(v3 + 4 * v8 + 2676) << v9;
            *(_DWORD *)(v3 + 5812) = v10 + v9;
          }
          else
          {
            WORD2(v3) = *(_WORD *)(v3 + 4 * v8 + 2676);
            v11 = WORD2(v3) << v9;
            v12 = *(_DWORD *)(v3 + 8);
            *(_WORD *)(v3 + 5808) |= v11;
            *(_BYTE *)(v12 + *(_DWORD *)(v3 + 20)) = *(_BYTE *)(v3 + 5808);
            v13 = *(_DWORD *)(v3 + 8);
            LOBYTE(v12) = *(_BYTE *)(v3 + 5809);
            v14 = *(_DWORD *)(v3 + 20) + 1;
            *(_DWORD *)(v3 + 20) = v14;
            *(_BYTE *)(v14 + v13) = v12;
            v15 = *(_DWORD *)(v3 + 5812);
            ++*(_DWORD *)(v3 + 20);
            *(_WORD *)(v3 + 5808) = WORD2(v3) >> (16 - v15);
            *(_DWORD *)(v3 + 5812) = v15 + v10 - 16;
            HIDWORD(v3) = v68;
          }
          v68 = --HIDWORD(v3);
        }
        while ( HIDWORD(v3) );
        goto LABEL_39;
      }
      if ( v8 )
      {
        if ( v8 != v65 )
        {
          v16 = *(_DWORD *)(v3 + 5812);
          v17 = *(unsigned __int16 *)(v3 + 4 * v8 + 2678);
          if ( v16 <= 16 - (unsigned __int16)v17 )
          {
            *(_WORD *)(v3 + 5808) |= *(_WORD *)(v3 + 4 * v8 + 2676) << v16;
            *(_DWORD *)(v3 + 5812) = v17 + v16;
          }
          else
          {
            WORD2(v3) = *(_WORD *)(v3 + 4 * v8 + 2676);
            v18 = WORD2(v3) << v16;
            v19 = *(_DWORD *)(v3 + 8);
            *(_WORD *)(v3 + 5808) |= v18;
            *(_BYTE *)(v19 + *(_DWORD *)(v3 + 20)) = *(_BYTE *)(v3 + 5808);
            v20 = *(_DWORD *)(v3 + 8);
            LOBYTE(v19) = *(_BYTE *)(v3 + 5809);
            v21 = *(_DWORD *)(v3 + 20) + 1;
            *(_DWORD *)(v3 + 20) = v21;
            *(_BYTE *)(v21 + v20) = v19;
            v22 = *(_DWORD *)(v3 + 5812);
            ++*(_DWORD *)(v3 + 20);
            *(_WORD *)(v3 + 5808) = WORD2(v3) >> (16 - v22);
            *(_DWORD *)(v3 + 5812) = v22 + v17 - 16;
            HIDWORD(v3) = v68;
          }
          v68 = --HIDWORD(v3);
        }
        v23 = *(_DWORD *)(v3 + 5812);
        v24 = *(unsigned __int16 *)(v3 + 2742);
        if ( v23 <= 16 - (unsigned __int16)v24 )
        {
          *(_WORD *)(v3 + 5808) |= *(_WORD *)(v3 + 2740) << v23;
          *(_DWORD *)(v3 + 5812) = v24 + v23;
        }
        else
        {
          WORD2(v3) = *(_WORD *)(v3 + 2740);
          v25 = WORD2(v3) << v23;
          v26 = *(_DWORD *)(v3 + 8);
          *(_WORD *)(v3 + 5808) |= v25;
          *(_BYTE *)(v26 + *(_DWORD *)(v3 + 20)) = *(_BYTE *)(v3 + 5808);
          v27 = *(_DWORD *)(v3 + 8);
          LOBYTE(v26) = *(_BYTE *)(v3 + 5809);
          v28 = *(_DWORD *)(v3 + 20) + 1;
          *(_DWORD *)(v3 + 20) = v28;
          *(_BYTE *)(v28 + v27) = v26;
          v29 = *(_DWORD *)(v3 + 5812);
          ++*(_DWORD *)(v3 + 20);
          *(_WORD *)(v3 + 5808) = WORD2(v3) >> (16 - v29);
          *(_DWORD *)(v3 + 5812) = v29 + v24 - 16;
          HIDWORD(v3) = v68;
        }
        v30 = *(_DWORD *)(v3 + 5812);
        if ( v30 > 14 )
        {
          HIDWORD(v3) -= 3;
          v31 = HIDWORD(v3) << v30;
          v32 = *(_DWORD *)(v3 + 8);
          *(_WORD *)(v3 + 5808) |= v31;
          *(_BYTE *)(v32 + *(_DWORD *)(v3 + 20)) = *(_BYTE *)(v3 + 5808);
          v33 = *(_DWORD *)(v3 + 8);
          LOBYTE(v32) = *(_BYTE *)(v3 + 5809);
          v34 = *(_DWORD *)(v3 + 20) + 1;
          *(_DWORD *)(v3 + 20) = v34;
          *(_BYTE *)(v34 + v33) = v32;
          v35 = *(_DWORD *)(v3 + 5812);
          ++*(_DWORD *)(v3 + 20);
          *(_DWORD *)(v3 + 5812) = v35 - 14;
          *(_WORD *)(v3 + 5808) = WORD2(v3) >> (16 - v35);
          goto LABEL_39;
        }
        *(_WORD *)(v3 + 5808) |= (HIDWORD(v3) - 3) << v30;
        v36 = v30 + 2;
      }
      else if ( SHIDWORD(v3) > 10 )
      {
        v50 = *(_DWORD *)(v3 + 5812);
        v51 = *(unsigned __int16 *)(v3 + 2750);
        if ( v50 <= 16 - (unsigned __int16)v51 )
        {
          *(_WORD *)(v3 + 5808) |= *(_WORD *)(v3 + 2748) << v50;
          *(_DWORD *)(v3 + 5812) = v51 + v50;
        }
        else
        {
          WORD2(v3) = *(_WORD *)(v3 + 2748);
          v52 = WORD2(v3) << v50;
          v53 = *(_DWORD *)(v3 + 8);
          *(_WORD *)(v3 + 5808) |= v52;
          *(_BYTE *)(v53 + *(_DWORD *)(v3 + 20)) = *(_BYTE *)(v3 + 5808);
          v54 = *(_DWORD *)(v3 + 8);
          LOBYTE(v53) = *(_BYTE *)(v3 + 5809);
          v55 = *(_DWORD *)(v3 + 20) + 1;
          *(_DWORD *)(v3 + 20) = v55;
          *(_BYTE *)(v55 + v54) = v53;
          v56 = *(_DWORD *)(v3 + 5812);
          ++*(_DWORD *)(v3 + 20);
          *(_WORD *)(v3 + 5808) = WORD2(v3) >> (16 - v56);
          *(_DWORD *)(v3 + 5812) = v56 + v51 - 16;
          HIDWORD(v3) = v68;
        }
        v57 = *(_DWORD *)(v3 + 5812);
        if ( v57 > 9 )
        {
          HIDWORD(v3) -= 11;
          v58 = HIDWORD(v3) << v57;
          v59 = *(_DWORD *)(v3 + 8);
          *(_WORD *)(v3 + 5808) |= v58;
          *(_BYTE *)(v59 + *(_DWORD *)(v3 + 20)) = *(_BYTE *)(v3 + 5808);
          v60 = *(_DWORD *)(v3 + 8);
          LOBYTE(v59) = *(_BYTE *)(v3 + 5809);
          v61 = *(_DWORD *)(v3 + 20) + 1;
          *(_DWORD *)(v3 + 20) = v61;
          *(_BYTE *)(v61 + v60) = v59;
          v62 = *(_DWORD *)(v3 + 5812);
          ++*(_DWORD *)(v3 + 20);
          *(_DWORD *)(v3 + 5812) = v62 - 9;
          *(_WORD *)(v3 + 5808) = WORD2(v3) >> (16 - v62);
          goto LABEL_39;
        }
        *(_WORD *)(v3 + 5808) |= (HIDWORD(v3) - 11) << v57;
        v36 = v57 + 7;
      }
      else
      {
        v37 = *(_DWORD *)(v3 + 5812);
        v38 = *(unsigned __int16 *)(v3 + 2746);
        if ( v37 <= 16 - (unsigned __int16)v38 )
        {
          *(_WORD *)(v3 + 5808) |= *(_WORD *)(v3 + 2744) << v37;
          *(_DWORD *)(v3 + 5812) = v38 + v37;
        }
        else
        {
          WORD2(v3) = *(_WORD *)(v3 + 2744);
          v39 = WORD2(v3) << v37;
          v40 = *(_DWORD *)(v3 + 8);
          *(_WORD *)(v3 + 5808) |= v39;
          *(_BYTE *)(v40 + *(_DWORD *)(v3 + 20)) = *(_BYTE *)(v3 + 5808);
          v41 = *(_DWORD *)(v3 + 8);
          LOBYTE(v40) = *(_BYTE *)(v3 + 5809);
          v42 = *(_DWORD *)(v3 + 20) + 1;
          *(_DWORD *)(v3 + 20) = v42;
          *(_BYTE *)(v42 + v41) = v40;
          v43 = *(_DWORD *)(v3 + 5812);
          ++*(_DWORD *)(v3 + 20);
          *(_WORD *)(v3 + 5808) = WORD2(v3) >> (16 - v43);
          *(_DWORD *)(v3 + 5812) = v43 + v38 - 16;
          HIDWORD(v3) = v68;
        }
        v44 = *(_DWORD *)(v3 + 5812);
        if ( v44 > 13 )
        {
          HIDWORD(v3) -= 3;
          v45 = HIDWORD(v3) << v44;
          v46 = *(_DWORD *)(v3 + 8);
          *(_WORD *)(v3 + 5808) |= v45;
          *(_BYTE *)(v46 + *(_DWORD *)(v3 + 20)) = *(_BYTE *)(v3 + 5808);
          v47 = *(_DWORD *)(v3 + 8);
          LOBYTE(v46) = *(_BYTE *)(v3 + 5809);
          v48 = *(_DWORD *)(v3 + 20) + 1;
          *(_DWORD *)(v3 + 20) = v48;
          *(_BYTE *)(v48 + v47) = v46;
          v49 = *(_DWORD *)(v3 + 5812);
          ++*(_DWORD *)(v3 + 20);
          *(_DWORD *)(v3 + 5812) = v49 - 13;
          *(_WORD *)(v3 + 5808) = WORD2(v3) >> (16 - v49);
          goto LABEL_39;
        }
        *(_WORD *)(v3 + 5808) |= (HIDWORD(v3) - 3) << v44;
        v36 = v44 + 3;
      }
      *(_DWORD *)(v3 + 5812) = v36;
LABEL_39:
      v4 = v67;
      HIDWORD(v3) = 0;
      v65 = v8;
      if ( v67 )
      {
        if ( v8 == v67 )
        {
          v5 = 6;
          v6 = 3;
        }
        else
        {
          v5 = 7;
          v6 = 4;
        }
      }
      else
      {
        v5 = 138;
        v6 = 3;
      }
LABEL_44:
      v63 = v66 == 1;
      v69 += 2;
      --v66;
    }
    while ( !v63 );
  }
  return v3;
}

/* ===== sub_62014F00 ===== */
/* 62014F00..62014FAB  171 B */
BOOL __cdecl sub_62014F00(_DWORD *a1, int a2, int a3)
{
  unsigned int v3; // esi
  int v4; // ecx

  *(_WORD *)(a1[1447] + 2 * a1[1446]) = a2;
  *(_BYTE *)(a1[1444] + a1[1446]++) = a3;
  if ( a2 )
  {
    v3 = a2 - 1;
    ++a1[1450];
    ++LOWORD(a1[(unsigned __int8)byte_620272CC[a3] + 292]);
    if ( (unsigned int)(a2 - 1) >= 0x100 )
      v4 = (unsigned __int8)byte_620271CC[v3 >> 7];
    else
      v4 = (unsigned __int8)byte_620270CC[v3];
    ++LOWORD(a1[v4 + 608]);
  }
  else
  {
    ++LOWORD(a1[a3 + 35]);
  }
  return a1[1446] == a1[1445] - 1;
}

/* ===== sub_62014FB0 ===== */
/* 62014FB0..620153EB  1083 B */
int __cdecl sub_62014FB0(int a1, int a2, int a3)
{
  int result; // eax
  unsigned int v4; // ecx
  int v5; // ebp
  int v6; // edi
  int v7; // edx
  int v8; // ecx
  unsigned __int16 v9; // si
  int v10; // edx
  int v11; // ecx
  int v12; // ebx
  int v13; // edx
  int v14; // edx
  int v15; // ecx
  int v16; // ecx
  int v17; // ebx
  int v18; // esi
  unsigned __int16 v19; // si
  int v20; // ebp
  int v21; // ebx
  char v22; // cl
  int v23; // ebx
  __int16 v24; // si
  int v25; // ecx
  __int16 v26; // bp
  int v27; // ecx
  int v28; // esi
  int v29; // edx
  int v30; // ecx
  int v31; // ebp
  int v32; // ebx
  char v33; // cl
  int v34; // ebx
  unsigned int v35; // edi
  int v36; // ebx
  int v37; // ecx
  int v38; // esi
  unsigned __int16 v39; // dx
  int v40; // ebp
  int v41; // ebx
  char v42; // cl
  int v43; // ebx
  int v44; // edx
  int v45; // edx
  unsigned int v46; // edi
  int v47; // ecx
  unsigned int v48; // esi
  int v49; // ecx
  int v50; // ebx
  int v51; // esi
  int v52; // esi
  int v53; // ecx
  int v54; // esi
  unsigned __int16 v55; // dx
  int v56; // edi
  int v57; // ecx
  int v58; // ebx
  int v59; // edi
  int v60; // edi
  int v61; // [esp+10h] [ebp-8h]
  unsigned int v62; // [esp+14h] [ebp-4h]
  int v63; // [esp+1Ch] [ebp+4h]
  int v64; // [esp+1Ch] [ebp+4h]

  result = a1;
  v4 = 0;
  v5 = a2;
  if ( *(_DWORD *)(a1 + 5784) )
  {
    while ( 1 )
    {
      v6 = *(unsigned __int16 *)(*(_DWORD *)(result + 5788) + 2 * v4);
      v7 = *(unsigned __int8 *)(v4 + *(_DWORD *)(result + 5776));
      v62 = v4 + 1;
      if ( !(_WORD)v6 )
        break;
      v16 = *(_DWORD *)(result + 5812);
      v17 = (unsigned __int8)byte_620272CC[v7];
      v63 = v17;
      v18 = *(unsigned __int16 *)(v5 + 4 * v17 + 1030);
      v61 = (unsigned __int16)v18;
      if ( v16 <= 16 - (unsigned __int16)v18 )
      {
        v26 = *(_WORD *)(a2 + 4 * v17 + 1028) << v16;
        v27 = *(_DWORD *)(result + 5812);
        *(_WORD *)(result + 5808) |= v26;
        v25 = v18 + v27;
      }
      else
      {
        v19 = *(_WORD *)(a2 + 4 * v17 + 1028);
        v20 = *(_DWORD *)(result + 8);
        *(_WORD *)(result + 5808) |= v19 << v16;
        *(_BYTE *)(*(_DWORD *)(result + 20) + v20) = *(_BYTE *)(result + 5808);
        v21 = *(_DWORD *)(result + 20) + 1;
        v22 = *(_BYTE *)(result + 5809);
        *(_DWORD *)(result + 20) = v21;
        *(_BYTE *)(*(_DWORD *)(result + 8) + v21) = v22;
        v23 = *(_DWORD *)(result + 5812);
        ++*(_DWORD *)(result + 20);
        v24 = v19 >> (16 - v23);
        v25 = v23 + v61 - 16;
        v17 = v63;
        *(_WORD *)(result + 5808) = v24;
      }
      *(_DWORD *)(result + 5812) = v25;
      v28 = dword_62026A88[v17];
      if ( v28 )
      {
        v29 = v7 - dword_620273CC[v17];
        v30 = *(_DWORD *)(result + 5812);
        if ( v30 <= 16 - v28 )
        {
          *(_WORD *)(result + 5808) |= v29 << v30;
          *(_DWORD *)(result + 5812) = v28 + v30;
        }
        else
        {
          v31 = *(_DWORD *)(result + 8);
          *(_WORD *)(result + 5808) |= v29 << v30;
          *(_BYTE *)(*(_DWORD *)(result + 20) + v31) = *(_BYTE *)(result + 5808);
          v32 = *(_DWORD *)(result + 20) + 1;
          v33 = *(_BYTE *)(result + 5809);
          *(_DWORD *)(result + 20) = v32;
          *(_BYTE *)(*(_DWORD *)(result + 8) + v32) = v33;
          v34 = *(_DWORD *)(result + 5812);
          ++*(_DWORD *)(result + 20);
          *(_WORD *)(result + 5808) = (unsigned __int16)v29 >> (16 - v34);
          *(_DWORD *)(result + 5812) = v34 + v28 - 16;
        }
      }
      v35 = v6 - 1;
      if ( v35 >= 0x100 )
        v36 = (unsigned __int8)byte_620271CC[v35 >> 7];
      else
        v36 = (unsigned __int8)byte_620270CC[v35];
      v37 = *(_DWORD *)(result + 5812);
      v38 = *(unsigned __int16 *)(a3 + 4 * v36 + 2);
      v64 = v36;
      if ( v37 <= 16 - (unsigned __int16)v38 )
      {
        v5 = a2;
        *(_WORD *)(result + 5808) |= *(_WORD *)(a3 + 4 * v36) << v37;
        *(_DWORD *)(result + 5812) = v38 + v37;
      }
      else
      {
        v39 = *(_WORD *)(a3 + 4 * v36);
        v40 = *(_DWORD *)(result + 8);
        *(_WORD *)(result + 5808) |= v39 << v37;
        *(_BYTE *)(*(_DWORD *)(result + 20) + v40) = *(_BYTE *)(result + 5808);
        v41 = *(_DWORD *)(result + 20) + 1;
        v42 = *(_BYTE *)(result + 5809);
        *(_DWORD *)(result + 20) = v41;
        *(_BYTE *)(*(_DWORD *)(result + 8) + v41) = v42;
        v43 = *(_DWORD *)(result + 5812);
        ++*(_DWORD *)(result + 20);
        v5 = a2;
        *(_WORD *)(result + 5808) = v39 >> (16 - v43);
        v44 = v43 + v38 - 16;
        v36 = v64;
        *(_DWORD *)(result + 5812) = v44;
      }
      v45 = dword_62026AFC[v36];
      if ( !v45 )
        goto LABEL_24;
      v46 = v35 - dword_62027440[v36];
      v47 = *(_DWORD *)(result + 5812);
      if ( v47 <= 16 - v45 )
      {
        *(_WORD *)(result + 5808) |= v46 << v47;
        v15 = v45 + v47;
LABEL_23:
        *(_DWORD *)(result + 5812) = v15;
        goto LABEL_24;
      }
      v48 = v46 << v47;
      v49 = *(_DWORD *)(result + 8);
      *(_WORD *)(result + 5808) |= v48;
      *(_BYTE *)(v49 + *(_DWORD *)(result + 20)) = *(_BYTE *)(result + 5808);
      v50 = *(_DWORD *)(result + 8);
      LOBYTE(v49) = *(_BYTE *)(result + 5809);
      v51 = *(_DWORD *)(result + 20) + 1;
      *(_DWORD *)(result + 20) = v51;
      *(_BYTE *)(v51 + v50) = v49;
      v52 = *(_DWORD *)(result + 5812);
      ++*(_DWORD *)(result + 20);
      *(_DWORD *)(result + 5812) = v52 + v45 - 16;
      *(_WORD *)(result + 5808) = (unsigned __int16)v46 >> (16 - v52);
LABEL_24:
      v4 = v62;
      if ( v62 >= *(_DWORD *)(result + 5784) )
        goto LABEL_25;
    }
    LOWORD(v6) = *(_WORD *)(v5 + 4 * v7 + 2);
    v8 = *(_DWORD *)(result + 5812);
    if ( v8 <= 16 - (unsigned __int16)v6 )
    {
      *(_WORD *)(result + 5808) |= *(_WORD *)(v5 + 4 * v7) << v8;
      v15 = v6 + v8;
    }
    else
    {
      v9 = *(_WORD *)(v5 + 4 * v7);
      v10 = v9 << v8;
      v11 = *(_DWORD *)(result + 8);
      *(_WORD *)(result + 5808) |= v10;
      *(_BYTE *)(v11 + *(_DWORD *)(result + 20)) = *(_BYTE *)(result + 5808);
      v12 = *(_DWORD *)(result + 8);
      v13 = *(_DWORD *)(result + 20) + 1;
      *(_DWORD *)(result + 20) = v13;
      *(_BYTE *)(v13 + v12) = *(_BYTE *)(result + 5809);
      v14 = *(_DWORD *)(result + 5812);
      ++*(_DWORD *)(result + 20);
      v15 = v14 + v6 - 16;
      *(_WORD *)(result + 5808) = v9 >> (16 - v14);
    }
    goto LABEL_23;
  }
LABEL_25:
  v53 = *(_DWORD *)(result + 5812);
  v54 = *(unsigned __int16 *)(v5 + 1026);
  if ( v53 <= 16 - (unsigned __int16)v54 )
  {
    *(_WORD *)(result + 5808) |= *(_WORD *)(v5 + 1024) << v53;
    *(_DWORD *)(result + 5812) = v54 + v53;
  }
  else
  {
    v55 = *(_WORD *)(v5 + 1024);
    v56 = v55 << v53;
    v57 = *(_DWORD *)(result + 8);
    *(_WORD *)(result + 5808) |= v56;
    *(_BYTE *)(v57 + *(_DWORD *)(result + 20)) = *(_BYTE *)(result + 5808);
    v58 = *(_DWORD *)(result + 8);
    LOBYTE(v57) = *(_BYTE *)(result + 5809);
    v59 = *(_DWORD *)(result + 20) + 1;
    *(_DWORD *)(result + 20) = v59;
    *(_BYTE *)(v59 + v58) = v57;
    v60 = *(_DWORD *)(result + 5812);
    ++*(_DWORD *)(result + 20);
    *(_WORD *)(result + 5808) = v55 >> (16 - v60);
    *(_DWORD *)(result + 5812) = v60 + v54 - 16;
  }
  *(_DWORD *)(result + 5804) = *(unsigned __int16 *)(v5 + 1026);
  return result;
}

/* ===== sub_620153F0 ===== */
/* 620153F0..62015464  116 B */
BOOL __cdecl sub_620153F0(int a1)
{
  unsigned int v1; // edi
  unsigned int v2; // edx
  unsigned __int16 *v3; // eax
  int v4; // ecx
  unsigned __int16 v5; // si
  unsigned __int16 *v6; // eax
  int v7; // ecx
  unsigned __int16 v8; // bp
  unsigned __int16 *v9; // ecx
  int v10; // eax
  unsigned __int16 v11; // si
  unsigned int v12; // edi
  BOOL result; // eax

  v1 = 0;
  v2 = 0;
  v3 = (unsigned __int16 *)(a1 + 140);
  v4 = 7;
  do
  {
    v5 = *v3;
    v3 += 2;
    v2 += v5;
    --v4;
  }
  while ( v4 );
  v6 = (unsigned __int16 *)(a1 + 168);
  v7 = 121;
  do
  {
    v8 = *v6;
    v6 += 2;
    v1 += v8;
    --v7;
  }
  while ( v7 );
  v9 = (unsigned __int16 *)(a1 + 652);
  v10 = 128;
  do
  {
    v11 = *v9;
    v9 += 2;
    v2 += v11;
    --v10;
  }
  while ( v10 );
  v12 = v1 >> 2;
  result = v2 <= v12;
  *(_BYTE *)(a1 + 28) = v2 <= v12;
  return result;
}

/* ===== sub_62015470 ===== */
/* 62015470..6201548F  31 B */
unsigned int __cdecl sub_62015470(unsigned int a1, int a2)
{
  unsigned int v4; // eax
  int v5; // esi

  v4 = 0;
  do
  {
    v5 = a1 & 1;
    a1 >>= 1;
    v4 = 2 * (v5 | v4);
    --a2;
  }
  while ( a2 > 0 );
  return v4 >> 1;
}

/* ===== sub_62015490 ===== */
/* 62015490..6201551B  139 B */
int __cdecl sub_62015490(int a1)
{
  int result; // eax
  int v2; // ecx
  int v3; // esi
  int v4; // edx
  unsigned __int8 v5; // cl

  result = a1;
  v2 = *(_DWORD *)(a1 + 5812);
  if ( v2 == 16 )
  {
    *(_BYTE *)(*(_DWORD *)(a1 + 8) + *(_DWORD *)(a1 + 20)) = *(_BYTE *)(a1 + 5808);
    v3 = *(_DWORD *)(a1 + 8);
    v4 = *(_DWORD *)(a1 + 20) + 1;
    *(_DWORD *)(a1 + 20) = v4;
    *(_BYTE *)(v3 + v4) = *(_BYTE *)(a1 + 5809);
    ++*(_DWORD *)(a1 + 20);
    *(_WORD *)(a1 + 5808) = 0;
    *(_DWORD *)(a1 + 5812) = 0;
  }
  else if ( v2 >= 8 )
  {
    *(_BYTE *)(*(_DWORD *)(a1 + 8) + *(_DWORD *)(a1 + 20)) = *(_BYTE *)(a1 + 5808);
    v5 = *(_BYTE *)(a1 + 5809);
    ++*(_DWORD *)(a1 + 20);
    *(_WORD *)(a1 + 5808) = v5;
    *(_DWORD *)(a1 + 5812) -= 8;
  }
  return result;
}

/* ===== sub_62015520 ===== */
/* 62015520..6201559C  124 B */
int __cdecl sub_62015520(int a1)
{
  int result; // eax
  int v2; // edx
  int v3; // esi
  int v4; // edx

  result = a1;
  v2 = *(_DWORD *)(a1 + 5812);
  if ( v2 <= 8 )
  {
    if ( v2 > 0 )
      *(_BYTE *)(*(_DWORD *)(a1 + 8) + (*(_DWORD *)(a1 + 20))++) = *(_BYTE *)(a1 + 5808);
    *(_WORD *)(a1 + 5808) = 0;
    *(_DWORD *)(a1 + 5812) = 0;
  }
  else
  {
    *(_BYTE *)(*(_DWORD *)(a1 + 8) + *(_DWORD *)(a1 + 20)) = *(_BYTE *)(a1 + 5808);
    v3 = *(_DWORD *)(a1 + 8);
    v4 = *(_DWORD *)(a1 + 20) + 1;
    *(_DWORD *)(a1 + 20) = v4;
    *(_BYTE *)(v3 + v4) = *(_BYTE *)(a1 + 5809);
    ++*(_DWORD *)(a1 + 20);
    *(_WORD *)(a1 + 5808) = 0;
    *(_DWORD *)(a1 + 5812) = 0;
  }
  return result;
}

/* ===== sub_620155A0 ===== */
/* 620155A0..62015637  151 B */
_BYTE *__cdecl sub_620155A0(_DWORD *a1, _BYTE *a2, int a3, int a4)
{
  int v4; // edi
  int v5; // edx
  int v6; // edi
  int v7; // ecx
  int v8; // edi
  int v9; // ecx
  _BYTE *result; // eax
  int v11; // ecx

  sub_62015520((int)a1);
  a1[1451] = 8;
  if ( a4 )
  {
    *(_BYTE *)(a1[5] + a1[2]) = a3;
    v4 = a1[2];
    v5 = a1[5] + 1;
    a1[5] = v5;
    *(_BYTE *)(v5 + v4) = BYTE1(a3);
    v6 = a1[2];
    v7 = a1[5] + 1;
    a1[5] = v7;
    *(_BYTE *)(v7 + v6) = ~(_BYTE)a3;
    v8 = a1[5] + 1;
    v9 = a1[2];
    a1[5] = v8;
    *(_BYTE *)(v8 + v9) = ~BYTE1(a3);
    ++a1[5];
  }
  result = (_BYTE *)(a3 - 1);
  if ( a3 )
  {
    v11 = a3;
    result = a2;
    do
    {
      *(_BYTE *)(a1[5] + a1[2]) = *result++;
      --v11;
      ++a1[5];
    }
    while ( v11 );
  }
  return result;
}

/* ===== sub_62015640 ===== */
/* 62015640..620156DE  158 B */
int __cdecl sub_62015640(unsigned __int8 *a1, unsigned __int8 **a2, unsigned __int8 *a3, unsigned __int8 *a4)
{
  unsigned __int8 *v4; // eax
  int result; // eax
  int v6; // esi
  unsigned __int8 *v7[14]; // [esp+8h] [ebp-38h] BYREF

  v7[1] = a4;
  v7[0] = a3;
  v4 = *a2;
  v7[3] = a1;
  v7[4] = v4;
  v7[8] = 0;
  v7[9] = 0;
  result = sub_62012890(v7, -15, a113, 56);
  if ( !result )
  {
    v6 = sub_620129C0(v7, 4);
    if ( v6 == 1 )
    {
      *a2 = v7[5];
      return sub_62012840(v7);
    }
    else
    {
      sub_62012840(v7);
      result = -5;
      if ( v6 )
        return v6;
    }
  }
  return result;
}

/* ===== ?ZCompFn2Fn@@YAHPBD0H@Z ===== */
/* 620156E0..62015945  613 B */
int __cdecl ZCompFn2Fn(char *FileName, char *a2, int a3)
{
  FILE *v3; // esi
  FILE *v5; // ebp
  int i; // eax
  int v7; // eax
  _DWORD *v8; // ebx
  unsigned int v9; // edi
  int v10; // eax
  FILE *v11; // [esp-14h] [ebp-1024h]
  unsigned __int8 v12; // [esp+3h] [ebp-100Dh] BYREF
  int v13; // [esp+4h] [ebp-100Ch] BYREF
  int Buffer; // [esp+8h] [ebp-1008h] BYREF
  int v15; // [esp+Ch] [ebp-1004h] BYREF
  unsigned __int8 v16[4096]; // [esp+10h] [ebp-1000h] BYREF

  v15 = dword_6202CD18;
  if ( a3 >= 1 && a3 <= 9 )
    BYTE2(v15) = a3 + 48;
  v3 = fopen(FileName, Mode);
  if ( !v3 )
    return -1;
  v5 = fopen(a2, aWb);
  if ( v5 )
  {
    v13 = -1;
    for ( i = getc(v3); i != -1; i = getc(v3) )
    {
      v12 = i;
      v13 = sub_6200E280(v13, &v12, 1);
    }
    v13 = ~v13;
    Buffer = ftell(v3);
    rewind(v3);
    sub_62017B6A(&dword_6202CD0C, 1u, strlen((const char *)&dword_6202CD0C), v5);
    Buffer = sub_620139C0(Buffer);
    sub_62017B6A(&Buffer, 4u, 1u, v5);
    v13 = sub_620139C0(v13);
    sub_62017B6A(&v13, 4u, 1u, v5);
    fflush(v5);
    v7 = _fileno(v5);
    v8 = sub_6200FF10(v7, (char *)&v15);
    v11 = v3;
    if ( v8 )
    {
      v9 = sub_62017D20(v16, 1u, 0x1000u, v3);
      if ( (v3->_flag & 0x20) != 0 )
      {
LABEL_16:
        fclose(v3);
        sub_62010C10((int)v8);
        fclose(v5);
        return -1;
      }
      else
      {
        while ( v9 )
        {
          if ( v9 != sub_62010760((int)v8, v16, v9) )
          {
            fclose(v3);
            sub_62010C10((int)v8);
            fclose(v5);
            return 1;
          }
          v9 = sub_62017D20(v16, 1u, 0x1000u, v3);
          if ( (v3->_flag & 0x20) != 0 )
            goto LABEL_16;
        }
        v10 = sub_62010C10((int)v8);
        v11 = v3;
        if ( v10 )
          goto LABEL_11;
        fclose(v3);
        fclose(v5);
        return 0;
      }
    }
    else
    {
LABEL_11:
      fclose(v11);
      fclose(v5);
      return 1;
    }
  }
  else
  {
    fclose(v3);
    return -2;
  }
}

/* ===== ?ZUncompFn2Fn@@YAHPBD0@Z ===== */
/* 62015950..62015BE6  662 B */
char __cdecl ZUncompFn2Fn(char *FileName, char *a2)
{
  FILE *v2; // ebx
  char **v4; // ebp
  unsigned int v5; // ebx
  signed int v6; // esi
  bool v7; // zf
  signed int i; // edi
  FILE *v9; // edi
  FILE *v10; // esi
  int v11; // edi
  unsigned __int8 v12; // [esp+13h] [ebp-1015h] BYREF
  FILE *Stream; // [esp+14h] [ebp-1014h]
  __int16 v14; // [esp+18h] [ebp-1010h] BYREF
  char v15; // [esp+1Ah] [ebp-100Eh]
  int v16; // [esp+1Ch] [ebp-100Ch] BYREF
  FILE *v17; // [esp+20h] [ebp-1008h]
  int v18; // [esp+24h] [ebp-1004h] BYREF
  unsigned __int8 Buffer[4096]; // [esp+28h] [ebp-1000h] BYREF

  v2 = fopen(FileName, Mode);
  v17 = v2;
  if ( !v2 )
    return -1;
  Stream = fopen(a2, aWb);
  if ( Stream )
  {
    v14 = 0;
    v15 = 0;
    sub_62017D20(&v14, 1u, strlen((const char *)&dword_6202CD0C), v2);
    if ( !strcmp((const char *)&v14, (const char *)&dword_6202CD0C) )
    {
      sub_62017D20(&v16, 4u, 1u, v2);
      v16 = sub_620139D0(v16);
      sub_62017D20(&v18, 1u, 4u, v2);
      v18 = sub_620139D0(v18);
      v4 = (char **)sub_6200FF50(v2, Mode);
      if ( v4 )
      {
        v5 = -1;
        v6 = sub_620102D0(v4, Buffer, (char *)0x1000);
        v7 = v6 == 0;
        if ( v6 < 0 )
        {
LABEL_15:
          fclose(Stream);
          sub_62010C10((int)v4);
          fclose(v17);
          return 1;
        }
        else
        {
          while ( !v7 )
          {
            for ( i = 0; i < v6; v5 = sub_6200E280(v5, &v12, 1) )
              v12 = Buffer[i++];
            v9 = Stream;
            if ( v6 != sub_62017B6A(Buffer, 1u, v6, Stream) )
            {
              fclose(v9);
              sub_62010C10((int)v4);
              fclose(v17);
              return -2;
            }
            v6 = sub_620102D0(v4, Buffer, (char *)0x1000);
            v7 = v6 == 0;
            if ( v6 < 0 )
              goto LABEL_15;
          }
          v10 = Stream;
          fflush(Stream);
          v11 = ftell(v10);
          fclose(v10);
          sub_62010C10((int)v4);
          fclose(v17);
          if ( v11 == v16 )
            return v18 + v5 + 1 != 0 ? 0xFA : 0;
          else
            return -5;
        }
      }
      else
      {
        fclose(v2);
        fclose(Stream);
        return 1;
      }
    }
    else
    {
      fclose(v2);
      fclose(Stream);
      return -4;
    }
  }
  else
  {
    fclose(v2);
    return -2;
  }
}

/* ===== ?ZUncompressFn2Mem@@YAHPADPAPAEPAH@Z ===== */
/* 62015BF0..62015E9D  685 B */
int __cdecl ZUncompressFn2Mem(char *FileName, unsigned __int8 **a2, int *a3)
{
  FILE *v3; // esi
  unsigned __int8 *v5; // eax
  char **v6; // eax
  char **v7; // edi
  unsigned int v8; // ebp
  signed int v9; // ebx
  signed int i; // esi
  int v11; // eax
  int v12; // eax
  unsigned __int8 v13; // [esp+13h] [ebp-1019h] BYREF
  size_t Size; // [esp+14h] [ebp-1018h] BYREF
  __int16 Buffer; // [esp+18h] [ebp-1014h] BYREF
  char v16; // [esp+1Ah] [ebp-1012h]
  char **v17; // [esp+1Ch] [ebp-1010h]
  int v18; // [esp+20h] [ebp-100Ch] BYREF
  int v19; // [esp+24h] [ebp-1008h]
  FILE *v20; // [esp+28h] [ebp-1004h]
  unsigned __int8 v21[4096]; // [esp+2Ch] [ebp-1000h] BYREF

  v3 = fopen(FileName, Mode);
  v20 = v3;
  if ( !v3 )
    return -1;
  Buffer = 0;
  v16 = 0;
  sub_62017D20(&Buffer, 1u, strlen((const char *)&dword_6202CD0C), v3);
  if ( !strcmp((const char *)&Buffer, (const char *)&dword_6202CD0C) )
  {
    sub_62017D20(&Size, 4u, 1u, v3);
    Size = sub_620139D0(Size);
    sub_62017D20(&v18, 1u, 4u, v3);
    v18 = sub_620139D0(v18);
    v5 = (unsigned __int8 *)malloc(Size);
    *a2 = v5;
    if ( v5 )
    {
      *a3 = Size;
      v6 = (char **)sub_6200FF50(v3, Mode);
      v7 = v6;
      v17 = v6;
      if ( v6 )
      {
        v8 = -1;
        v19 = 0;
        v9 = sub_620102D0(v6, v21, (char *)0x1000);
        if ( v9 < 0 )
        {
LABEL_14:
          sub_62010C10((int)v7);
          fclose(v3);
          return 1;
        }
        else
        {
          while ( v9 )
          {
            for ( i = 0; i < v9; v8 = sub_6200E280(v8, &v13, 1) )
              v13 = v21[i++];
            v11 = v9 + v19;
            qmemcpy(&(*a2)[v19], v21, v9);
            v19 = v11;
            v12 = sub_620102D0(v17, v21, (char *)0x1000);
            v3 = v20;
            v7 = v17;
            v9 = v12;
            if ( v12 < 0 )
              goto LABEL_14;
          }
          sub_62010C10((int)v7);
          fclose(v3);
          if ( v19 == Size )
          {
            if ( ~v8 == v18 )
            {
              return 0;
            }
            else
            {
              sub_62017455(*a2);
              *a2 = 0;
              return -6;
            }
          }
          else
          {
            sub_62017455(*a2);
            *a2 = 0;
            return -5;
          }
        }
      }
      else
      {
        fclose(v3);
        sub_62017455(*a2);
        *a2 = 0;
        return 1;
      }
    }
    else
    {
      fclose(v3);
      return -3;
    }
  }
  else
  {
    fclose(v3);
    return -4;
  }
}

/* ===== ?ZUncompressMem2CMem@@YAHQAEHAAVCMem@@@Z ===== */
/* 62015EA0..62015FFA  346 B */
int __cdecl ZUncompressMem2CMem(unsigned __int8 *const a1, int a2, struct CMem *a3)
{
  unsigned __int8 *v3; // ebp
  unsigned int v5; // kr08_4
  unsigned __int8 *v6; // ebx
  unsigned __int8 *v7; // edi
  unsigned int v8; // eax
  int i; // esi
  unsigned __int8 *v10; // [esp+10h] [ebp-8h] BYREF
  int v11; // [esp+14h] [ebp-4h]

  LOWORD(v10) = 0;
  v3 = a1;
  BYTE2(v10) = 0;
  qmemcpy(&v10, a1, strlen((const char *)&dword_6202CD0C));
  if ( strcmp((const char *)&v10, (const char *)&dword_6202CD0C) )
    return -4;
  v5 = strlen((const char *)&dword_6202CD0C) + 1;
  v6 = (unsigned __int8 *)sub_620139D0(*(_DWORD *)&v3[v5 - 1]);
  v11 = sub_620139D0(*(_DWORD *)&v3[v5 + 3]);
  v7 = (unsigned __int8 *)CMem::Alloc(a3, (size_t)v6);
  if ( !v7 )
    return -3;
  v10 = v6;
  if ( sub_62015640(v7, &v10, &v3[v5 + 7], (unsigned __int8 *)(a2 - (v5 - 1 + 8))) )
  {
    CMem::Free(a3);
    return 1;
  }
  else
  {
    v8 = -1;
    for ( i = 0; i < (int)v10; ++i )
    {
      LOBYTE(a1) = v7[i];
      v8 = sub_6200E280(v8, (unsigned __int8 *)&a1, 1);
    }
    if ( ~v8 == v11 )
    {
      return 0;
    }
    else
    {
      CMem::Free(a3);
      return -6;
    }
  }
}

/* ===== ?ZUncompressMem2Mem@@YAHQAEHPAPAEPAH@Z ===== */
/* 62016000..6201616F  367 B */
int __cdecl ZUncompressMem2Mem(unsigned __int8 *const a1, int a2, unsigned __int8 **a3, int *a4)
{
  unsigned int v5; // kr08_4
  size_t v6; // ebx
  unsigned __int8 *v7; // eax
  unsigned int v8; // eax
  int i; // esi
  unsigned __int8 v10; // [esp+13h] [ebp-5h] BYREF
  int v11; // [esp+14h] [ebp-4h] BYREF

  LOWORD(v11) = 0;
  BYTE2(v11) = 0;
  qmemcpy(&v11, a1, strlen((const char *)&dword_6202CD0C));
  if ( strcmp((const char *)&v11, (const char *)&dword_6202CD0C) )
    return -4;
  v5 = strlen((const char *)&dword_6202CD0C) + 1;
  v6 = sub_620139D0(*(_DWORD *)&a1[v5 - 1]);
  v11 = sub_620139D0(*(_DWORD *)&a1[v5 + 3]);
  v7 = (unsigned __int8 *)malloc(v6);
  *a3 = v7;
  if ( !v7 )
    return -3;
  *a4 = v6;
  if ( sub_62015640(*a3, (unsigned __int8 **)a4, &a1[v5 + 7], (unsigned __int8 *)(a2 - (v5 - 1 + 8))) )
  {
    sub_62017455(*a3);
    *a3 = 0;
    return 1;
  }
  else
  {
    v8 = -1;
    for ( i = 0; i < *a4; ++i )
    {
      v10 = (*a3)[i];
      v8 = sub_6200E280(v8, &v10, 1);
    }
    if ( ~v8 == v11 )
    {
      return 0;
    }
    else
    {
      sub_62017455(*a3);
      *a3 = 0;
      return -6;
    }
  }
}

/* ===== sub_62016170 ===== */
/* 62016170..62016176  6 B */
char *sub_62016170()
{
  return a113;
}

/* ===== sub_620161A0 ===== */
/* 620161A0..620161B3  19 B */
int __cdecl sub_620161A0(int a1, int a2, int a3)
{
  return sub_62018578(a2, a3);
}

/* ===== sub_620161C0 ===== */
/* 620161C0..620161CC  12 B */
int __cdecl sub_620161C0(int a1, LPVOID lpMem)
{
  return sub_62017455(lpMem);
}

/* ===== CharNextExA ===== */
/* 620161D0..620161D6  6 B */
// attributes: thunk
LPSTR __stdcall CharNextExA(WORD CodePage, LPCSTR lpCurrentChar, DWORD dwFlags)
{
  return __imp_CharNextExA(CodePage, lpCurrentChar, dwFlags);
}

/* ===== CharLowerBuffA ===== */
/* 620161D6..620161DC  6 B */
// attributes: thunk
DWORD __stdcall CharLowerBuffA(LPSTR lpsz, DWORD cchLength)
{
  return __imp_CharLowerBuffA(lpsz, cchLength);
}

/* ===== wsprintfA ===== */
/* 620161DC..620161E2  6 B */
/* 反编译返回空 */

/* ===== CharPrevExA ===== */
/* 620161E2..620161E8  6 B */
// attributes: thunk
LPSTR __stdcall CharPrevExA(WORD CodePage, LPCSTR lpStart, LPCSTR lpCurrentChar, DWORD dwFlags)
{
  return __imp_CharPrevExA(CodePage, lpStart, lpCurrentChar, dwFlags);
}

/* ===== PostMessageA ===== */
/* 620161E8..620161EE  6 B */
// attributes: thunk
BOOL __stdcall PostMessageA(HWND hWnd, UINT Msg, WPARAM wParam, LPARAM lParam)
{
  return __imp_PostMessageA(hWnd, Msg, wParam, lParam);
}

/* ===== ??0_Lockit@std@@QAE@XZ ===== */
/* 620161EE..6201628A  156 B */
std::_Lockit *__thiscall std::_Lockit::_Lockit(std::_Lockit *this)
{
  LONG v2; // eax

  if ( Target == 2 )
    goto LABEL_10;
  if ( !Target )
  {
    v2 = InterlockedExchange(&Target, 1);
    if ( !v2 )
    {
      InitializeCriticalSection(&CriticalSection);
      atexit(loc_6201626C);
      Target = 2;
LABEL_10:
      EnterCriticalSection(&CriticalSection);
      return this;
    }
    if ( v2 == 2 )
      Target = 2;
  }
  while ( Target == 1 )
    Sleep(1u);
  if ( Target == 2 )
    goto LABEL_10;
  return this;
}

/* ===== ??1_Lockit@std@@QAE@XZ ===== */
/* 6201628A..6201629F  21 B */
void __thiscall std::_Lockit::~_Lockit(std::_Lockit *this)
{
  if ( Target == 2 )
    LeaveCriticalSection(&CriticalSection);
}

/* ===== ?_Xlen@std@@YAXXZ ===== */
/* 6201629F..620162F9  90 B */
void __stdcall __noreturn std::_Xlen(int a1)
{
  size_t v1; // eax
  void **pExceptionObject; // [esp+4h] [ebp-3Ch] BYREF
  _DWORD v3[4]; // [esp+20h] [ebp-20h] BYREF
  char v4; // [esp+33h] [ebp-Dh]
  int v5; // [esp+3Ch] [ebp-4h]

  LOBYTE(v3[0]) = v4;
  std::string::_Tidy(v3, 0);
  v1 = strlen("string too long");
  sub_62008FC0((int)v3, "string too long", v1);
  v5 = 0;
  sub_620162F9(v3);
  pExceptionObject = &std::length_error::`vftable';
  _CxxThrowException(&pExceptionObject, (_ThrowInfo *)&_TI3_AVlength_error_std__);
}

/* ===== sub_620162F9 ===== */
/* 620162F9..6201635D  100 B */
exception *__thiscall sub_620162F9(exception *this, _BYTE *a2)
{
  char *v4[4]; // [esp+10h] [ebp-10h] BYREF

  v4[0] = Buffer;
  exception::exception(this, (const char *const *)v4);
  v4[3] = 0;
  *((_BYTE *)this + 12) = *a2;
  std::string::_Tidy((_DWORD *)this + 3, 0);
  std::string::assign(a2, 0, -1);
  *(_DWORD *)this = &std::logic_error::`vftable';
  return this;
}

/* ===== sub_6201635D ===== */
/* 6201635D..6201636A  13 B */
// ?what@runtime_error@@UBEPBDXZ
// doubtful name
int *__thiscall sub_6201635D(_DWORD *this)
{
  int *result; // eax

  result = (int *)this[4];
  if ( !result )
    return &dword_62026280;
  return result;
}

/* ===== sub_6201636A ===== */
/* 6201636A..62016387  29 B */
void __thiscall __noreturn sub_6201636A(struct exception *this)
{
  _BYTE pExceptionObject[28]; // [esp+0h] [ebp-1Ch] BYREF

  sub_620163E0(this);
  _CxxThrowException(pExceptionObject, (_ThrowInfo *)&_TI2_AVlogic_error_std__);
}

/* ===== unknown_libname_3 ===== */
/* 62016387..620163C4  61 B */
// Microsoft VisualC 2-14/net runtime
int __thiscall unknown_libname_3(_DWORD *this)
{
  *this = &std::logic_error::`vftable';
  std::string::_Tidy(this + 3, 1);
  return sub_62018931(this);
}

/* ===== sub_620163C4 ===== */
/* 620163C4..620163E0  28 B */
_DWORD *__thiscall sub_620163C4(_DWORD *this, char a2)
{
  unknown_libname_3(this);
  if ( (a2 & 1) != 0 )
    sub_6200DC70(this);
  return this;
}

/* ===== sub_620163E0 ===== */
/* 620163E0..6201643D  93 B */
exception *__thiscall sub_620163E0(exception *this, struct exception *a2)
{
  exception::exception(this, a2);
  *((_BYTE *)this + 12) = *((_BYTE *)a2 + 12);
  std::string::_Tidy((_DWORD *)this + 3, 0);
  std::string::assign((char *)a2 + 12, 0, -1);
  *(_DWORD *)this = &std::logic_error::`vftable';
  return this;
}

/* ===== unknown_libname_4 ===== */
/* 6201643D..6201647A  61 B */
// Microsoft VisualC 2-14/net runtime
int __thiscall unknown_libname_4(_DWORD *this)
{
  *this = &std::logic_error::`vftable';
  std::string::_Tidy(this + 3, 1);
  return sub_62018931(this);
}

/* ===== sub_6201647A ===== */
/* 6201647A..62016497  29 B */
void __thiscall __noreturn sub_6201647A(struct exception *this)
{
  _BYTE pExceptionObject[28]; // [esp+0h] [ebp-1Ch] BYREF

  sub_620164B3(this);
  _CxxThrowException(pExceptionObject, (_ThrowInfo *)&_TI3_AVlength_error_std__);
}

/* ===== sub_62016497 ===== */
/* 62016497..620164B3  28 B */
_DWORD *__thiscall sub_62016497(_DWORD *this, char a2)
{
  unknown_libname_4(this);
  if ( (a2 & 1) != 0 )
    sub_6200DC70(this);
  return this;
}

/* ===== sub_620164B3 ===== */
/* 620164B3..620164CB  24 B */
exception *__thiscall sub_620164B3(exception *this, struct exception *a2)
{
  sub_620163E0(this, a2);
  *(_DWORD *)this = &std::length_error::`vftable';
  return this;
}

/* ===== ?_Xran@std@@YAXXZ ===== */
/* 620164CB..62016525  90 B */
void __cdecl __noreturn std::_Xran()
{
  size_t v0; // eax
  _DWORD pExceptionObject[7]; // [esp+4h] [ebp-3Ch] BYREF
  _DWORD v2[4]; // [esp+20h] [ebp-20h] BYREF
  char v3; // [esp+33h] [ebp-Dh]
  int v4; // [esp+3Ch] [ebp-4h]

  LOBYTE(v2[0]) = v3;
  std::string::_Tidy(v2, 0);
  v0 = strlen("invalid string position");
  sub_62008FC0((int)v2, "invalid string position", v0);
  v4 = 0;
  sub_620162F9((exception *)pExceptionObject, v2);
  pExceptionObject[0] = &std::out_of_range::`vftable';
  _CxxThrowException(pExceptionObject, (_ThrowInfo *)&_TI3_AVout_of_range_std__);
}

/* ===== unknown_libname_5 ===== */
/* 62016525..62016562  61 B */
// Microsoft VisualC 2-14/net runtime
int __thiscall unknown_libname_5(_DWORD *this)
{
  *this = &std::logic_error::`vftable';
  std::string::_Tidy(this + 3, 1);
  return sub_62018931(this);
}

/* ===== sub_62016562 ===== */
/* 62016562..6201657F  29 B */
void __thiscall __noreturn sub_62016562(struct exception *this)
{
  _BYTE pExceptionObject[28]; // [esp+0h] [ebp-1Ch] BYREF

  sub_6201659B(this);
  _CxxThrowException(pExceptionObject, (_ThrowInfo *)&_TI3_AVout_of_range_std__);
}

/* ===== sub_6201657F ===== */
/* 6201657F..6201659B  28 B */
_DWORD *__thiscall sub_6201657F(_DWORD *this, char a2)
{
  unknown_libname_5(this);
  if ( (a2 & 1) != 0 )
    sub_6200DC70(this);
  return this;
}

/* ===== sub_6201659B ===== */
/* 6201659B..620165B3  24 B */
exception *__thiscall sub_6201659B(exception *this, struct exception *a2)
{
  sub_620163E0(this, a2);
  *(_DWORD *)this = &std::out_of_range::`vftable';
  return this;
}

/* ===== ?assign@?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@std@@QAEAAV12@ABV12@II@Z ===== */
/* 620165B3..62016681  206 B */
int __thiscall std::string::assign(int this, _DWORD *a2, unsigned int a3, size_t a4)
{
  size_t v5; // esi
  int *v6; // eax
  int *v7; // eax
  int *v8; // eax
  int v9; // eax

  if ( a2[2] < a3 )
    std::_Xran();
  v5 = a2[2] - a3;
  if ( a4 < v5 )
    v5 = a4;
  if ( (_DWORD *)this == a2 )
  {
    sub_62007820(this, a3 + v5, 0xFFFFFFFF);
    sub_62007820(this, 0, a3);
  }
  else
  {
    if ( !v5 || v5 != a2[2] )
      goto LABEL_22;
    v6 = (int *)a2[1];
    if ( !v6 )
      v6 = &dword_62026280;
    if ( *((_BYTE *)v6 - 1) < 0xFEu )
    {
      std::string::_Tidy((_DWORD *)this, 1);
      v7 = (int *)a2[1];
      if ( !v7 )
        v7 = &dword_62026280;
      *(_DWORD *)(this + 4) = v7;
      *(_DWORD *)(this + 8) = a2[2];
      *(_DWORD *)(this + 12) = a2[3];
      ++*((_BYTE *)v7 - 1);
    }
    else
    {
LABEL_22:
      if ( sub_62007960((_DWORD *)this, v5, 1) )
      {
        v8 = (int *)a2[1];
        if ( !v8 )
          v8 = &dword_62026280;
        memcpy_0(*(void **)(this + 4), (char *)v8 + a3, v5);
        v9 = *(_DWORD *)(this + 4);
        *(_DWORD *)(this + 8) = v5;
        *(_BYTE *)(v9 + v5) = 0;
      }
    }
  }
  return this;
}

/* ===== unknown_libname_6 ===== */
/* 620166B1..620166DB  42 B */
// Microsoft VisualC 2-14/net runtime
int unknown_libname_6()
{
  if ( (byte_62030B08 & 1) == 0 )
    byte_62030B08 |= 1u;
  sub_620166DB();
  if ( (byte_62030B09 & 1) == 0 )
    byte_62030B09 |= 1u;
  return atexit(nullsub_6);
}

/* ===== sub_620166DB ===== */
/* 620166DB..620166E7  12 B */
int sub_620166DB()
{
  return atexit(nullsub_5);
}

/* ===== nullsub_6 ===== */
/* 620166F3..620166F4  1 B */
void __cdecl nullsub_6()
{
  ;
}

/* ===== ??_M@YGXPAXIHP6EX0@Z@Z ===== */
/* 620166F4..62016774  128 B */
void __stdcall `eh vector destructor iterator'(char *a1, unsigned int a2, int a3, void (__thiscall *a4)(void *))
{
  char *i; // [esp+30h] [ebp+8h]

  for ( i = &a1[a3 * a2]; --a3 >= 0; a4(i) )
    i -= a2;
}

/* ===== ?__ArrayUnwind@@YGXPAXIHP6EX0@Z@Z ===== */
/* 62016774..620167D2  94 B */
void __stdcall __ArrayUnwind(char *a1, unsigned int a2, int a3, void (*a4)(void))
{
  while ( --a3 >= 0 )
  {
    a1 -= a2;
    a4();
  }
}

/* ===== unknown_libname_7 ===== */
/* 620167D2..620167E8  22 B */
// Microsoft VisualC 2-14/net runtime
int __cdecl unknown_libname_7(_DWORD **a1)
{
  if ( **a1 == -529697949 )
    terminate();
  return 0;
}

/* ===== ?_JumpToContinuation@@YGXPAXPAUEHRegistrationNode@@@Z ===== */
/* 620167E8..62016815  45 B */
void __stdcall _JumpToContinuation(
        void (__stdcall *a1)(void *, struct EHRegistrationNode *),
        struct EHRegistrationNode *a2)
{
  a1(a1, a2);
}

/* ===== sub_6201681C ===== */
/* 6201681C..62016823  7 B */
// ?_CallMemberFunction0@@YGXPAX0@Z
// doubtful name
// positive sp value has been detected, the output may be wrong!
int __cdecl sub_6201681C(int a1, int a2)
{
  __int32 v3; // [esp-8h] [ebp-8h]
  _UNKNOWN *retaddr; // [esp+0h] [ebp+0h] BYREF

  return ((int (*)(void))_InterlockedExchange((volatile __int32 *)&retaddr, v3))();
}

/* ===== sub_62016823 ===== */
/* 62016823..6201682A  7 B */
// ?_CallMemberFunction0@@YGXPAX0@Z
// doubtful name
// positive sp value has been detected, the output may be wrong!
int __cdecl sub_62016823(int a1, int a2)
{
  __int32 v3; // [esp-8h] [ebp-8h]
  _UNKNOWN *retaddr; // [esp+0h] [ebp+0h] BYREF

  return ((int (*)(void))_InterlockedExchange((volatile __int32 *)&retaddr, v3))();
}

/* ===== sub_6201682A ===== */
/* 6201682A..62016831  7 B */
// ?_CallMemberFunction0@@YGXPAX0@Z
// doubtful name
// positive sp value has been detected, the output may be wrong!
int __cdecl sub_6201682A(int a1, int a2)
{
  __int32 v3; // [esp-8h] [ebp-8h]
  _UNKNOWN *retaddr; // [esp+0h] [ebp+0h] BYREF

  return ((int (*)(void))_InterlockedExchange((volatile __int32 *)&retaddr, v3))();
}

/* ===== ?_UnwindNestedFrames@@YGXPAUEHRegistrationNode@@PAUEHExceptionRecord@@@Z ===== */
/* 62016831..62016880  79 B */
void __userpurge _UnwindNestedFrames(
        struct _EXCEPTION_REGISTRATION_RECORD **a1@<ebx>,
        PVOID TargetFrame,
        PEXCEPTION_RECORD ExceptionRecord)
{
  DWORD ExceptionFlags; // eax

  RtlUnwind(TargetFrame, &_ReturnPoint_16567, ExceptionRecord, 0);
  ExceptionFlags = ExceptionRecord->ExceptionFlags;
  LOBYTE(ExceptionFlags) = ExceptionFlags & 0xFD;
  ExceptionRecord->ExceptionFlags = ExceptionFlags;
  *a1 = NtCurrentTeb()->NtTib.ExceptionList;
}

/* ===== ___CxxFrameHandler ===== */
/* 62016880..620168B6  54 B */
int __usercall __CxxFrameHandler@<eax>(
        struct _s_FuncInfo *a1@<eax>,
        struct EHExceptionRecord *a2,
        struct EHRegistrationNode *a3,
        struct _CONTEXT *a4,
        void *a5)
{
  return __InternalCxxFrameHandler(a2, a3, a4, a5, a1, 0, 0, 0);
}

/* ===== ___CxxLongjmpUnwind@4 ===== */
/* 620168B6..620168D0  26 B */
int __stdcall __CxxLongjmpUnwind(_DWORD *a1)
{
  return __FrameUnwindToState(a1[6], 0, a1[10], a1[7]);
}

/* ===== ?_CallCatchBlock2@@YAPAXPAUEHRegistrationNode@@PBU_s_FuncInfo@@PAXHK@Z ===== */
/* 620168D0..62016924  84 B */
void *__cdecl _CallCatchBlock2(
        struct EHRegistrationNode *a1,
        const struct _s_FuncInfo *a2,
        void *a3,
        int a4,
        unsigned int a5)
{
  return (void *)_CallSettingFrame(a3, a1, a5);
}

/* ===== ?CatchGuardHandler@@YA?AW4_EXCEPTION_DISPOSITION@@PAUEHExceptionRecord@@PAUCatchGuardRN@@PAX2@Z ===== */
/* 62016924..62016949  37 B */
enum _EXCEPTION_DISPOSITION __cdecl CatchGuardHandler(
        struct EHExceptionRecord *a1,
        struct CatchGuardRN *a2,
        struct _CONTEXT *a3)
{
  return __InternalCxxFrameHandler(
           a1,
           *((struct EHRegistrationNode **)a2 + 3),
           a3,
           0,
           *((struct _s_FuncInfo **)a2 + 2),
           *((_DWORD *)a2 + 4),
           (struct EHRegistrationNode *)a2,
           0);
}

/* ===== ?_CallSETranslator@@YAHPAUEHExceptionRecord@@PAUEHRegistrationNode@@PAX2PBU_s_FuncInfo@@H1@Z ===== */
/* 62016949..620169FF  182 B */
int __cdecl _CallSETranslator(
        struct EHExceptionRecord *a1,
        struct EHRegistrationNode *a2,
        void *a3,
        void *a4,
        const struct _s_FuncInfo *a5,
        int a6,
        struct EHRegistrationNode *a7)
{
  int v7; // eax
  struct _EXCEPTION_REGISTRATION_RECORD *ExceptionList; // ebx
  int v10; // [esp+0h] [ebp-40h] BYREF
  int v11; // [esp+Ch] [ebp-34h]
  _DWORD v12[11]; // [esp+10h] [ebp-30h] BYREF
  int v13; // [esp+3Ch] [ebp-4h]
  int savedregs; // [esp+40h] [ebp+0h] BYREF

  v12[3] = TranslatorGuardHandler;
  v12[4] = a5;
  v12[5] = a2;
  v12[6] = a6;
  v12[7] = a7;
  v13 = 0;
  v12[8] = &_ExceptionContinuation_16750;
  v12[9] = &v10;
  v12[10] = &savedregs;
  v12[2] = NtCurrentTeb()->NtTib.ExceptionList;
  v11 = 1;
  v12[0] = a1;
  v12[1] = a3;
  v7 = _getptd(a1->ExceptionCode, v12);
  (*(void (**)(void))(v7 + 104))();
  v11 = 0;
  if ( v13 )
  {
    ExceptionList = NtCurrentTeb()->NtTib.ExceptionList;
    ExceptionList->Next = ExceptionList->Next;
  }
  return v11;
}

/* ===== ?TranslatorGuardHandler@@YA?AW4_EXCEPTION_DISPOSITION@@PAUEHExceptionRecord@@PAUTranslatorGuardRN@@PAX2@Z ===== */
/* 620169FF..62016A74  117 B */
int __usercall TranslatorGuardHandler@<eax>(
        struct _EXCEPTION_REGISTRATION_RECORD **a1@<ebx>,
        struct EHExceptionRecord *ExceptionRecord,
        PVOID TargetFrame,
        struct _CONTEXT *a4)
{
  if ( (ExceptionRecord->ExceptionFlags & 0x66) != 0 )
  {
    *((_DWORD *)TargetFrame + 9) = 1;
    return 1;
  }
  else
  {
    __InternalCxxFrameHandler(
      ExceptionRecord,
      *((struct EHRegistrationNode **)TargetFrame + 3),
      a4,
      0,
      *((struct _s_FuncInfo **)TargetFrame + 2),
      *((_DWORD *)TargetFrame + 4),
      *((struct EHRegistrationNode **)TargetFrame + 5),
      1);
    if ( !*((_DWORD *)TargetFrame + 9) )
      _UnwindNestedFrames(a1, TargetFrame, (PEXCEPTION_RECORD)ExceptionRecord);
    return (*((int (**)(void))TargetFrame + 6))();
  }
}

/* ===== ?_GetRangeOfTrysToCheck@@YAPBU_s_TryBlockMapEntry@@PBU_s_FuncInfo@@HHPAI1@Z ===== */
/* 62016A74..62016AEF  123 B */
TryBlockMapEntry *__cdecl _GetRangeOfTrysToCheck(
        const struct _s_FuncInfo *a1,
        int a2,
        int a3,
        unsigned int *a4,
        unsigned int *a5)
{
  unsigned int nTryBlocks; // esi
  TryBlockMapEntry *pTryBlockMap; // ebx
  unsigned int v8; // eax
  unsigned int v9; // esi
  unsigned int v11; // [esp+Ch] [ebp-4h]
  const struct _s_FuncInfo *v12; // [esp+18h] [ebp+8h]

  nTryBlocks = a1->nTryBlocks;
  pTryBlockMap = a1->pTryBlockMap;
  v8 = nTryBlocks;
  v12 = (const struct _s_FuncInfo *)nTryBlocks;
  v11 = nTryBlocks;
  if ( a2 >= 0 )
  {
    do
    {
      if ( nTryBlocks == -1 )
        sub_62018F81();
      if ( pTryBlockMap[--nTryBlocks].tryHigh < a3 && a3 <= pTryBlockMap[nTryBlocks].catchHigh || nTryBlocks == -1 )
      {
        --a2;
        v11 = (unsigned int)v12;
        v12 = (const struct _s_FuncInfo *)nTryBlocks;
      }
    }
    while ( a2 >= 0 );
    v8 = v11;
  }
  v9 = nTryBlocks + 1;
  *a4 = v9;
  *a5 = v8;
  if ( v8 > a1->nTryBlocks || v9 > v8 )
    sub_62018F81();
  return &pTryBlockMap[v9];
}

/* ===== __global_unwind2 ===== */
/* 62016AF0..62016B10  32 B */
void __cdecl _global_unwind2(PVOID TargetFrame)
{
  RtlUnwind(TargetFrame, &gu_return, 0, 0);
}

/* ===== __unwind_handler ===== */
/* 62016B10..62016B32  34 B */
int __cdecl _unwind_handler(int a1, int a2, int a3, _DWORD *a4)
{
  int result; // eax

  result = 1;
  if ( (*(_DWORD *)(a1 + 4) & 6) != 0 )
  {
    *a4 = a2;
    return 3;
  }
  return result;
}

/* ===== __local_unwind2 ===== */
/* 62016B32..62016B9A  104 B */
int __cdecl _local_unwind2(int a1, int a2)
{
  int result; // eax
  int v3; // ebx
  int v4; // esi
  int v5; // esi
  struct _EXCEPTION_REGISTRATION_RECORD *ExceptionList; // [esp-8h] [ebp-1Ch]
  int (__cdecl *v7)(int, int, int, _DWORD *); // [esp-4h] [ebp-18h]

  v7 = _unwind_handler;
  ExceptionList = NtCurrentTeb()->NtTib.ExceptionList;
  while ( 1 )
  {
    result = a1;
    v3 = *(_DWORD *)(a1 + 8);
    v4 = *(_DWORD *)(a1 + 12);
    if ( v4 == -1 || v4 == a2 )
      break;
    v5 = 3 * v4;
    *(_DWORD *)(a1 + 12) = *(_DWORD *)(v3 + 4 * v5);
    if ( !*(_DWORD *)(v3 + 4 * v5 + 4) )
    {
      _NLG_Notify(257);
      (*(void (__cdecl **)(struct _EXCEPTION_REGISTRATION_RECORD *, int (__cdecl *)(int, int, int, _DWORD *)))(v3 + 4 * v5 + 8))(
        ExceptionList,
        v7);
    }
  }
  return result;
}

/* ===== __abnormal_termination ===== */
/* 62016B9A..62016BBD  35 B */
int __cdecl _abnormal_termination()
{
  int result; // eax
  struct _EXCEPTION_REGISTRATION_RECORD *ExceptionList; // ecx

  result = 0;
  ExceptionList = NtCurrentTeb()->NtTib.ExceptionList;
  if ( (int (__cdecl *)(int, int, int, _DWORD *))ExceptionList->Handler == _unwind_handler )
    return ExceptionList[1].Next == (struct _EXCEPTION_REGISTRATION_RECORD *)*((_DWORD *)ExceptionList[1].Handler + 3);
  return result;
}

/* ===== __NLG_Notify1 ===== */
/* 62016BBD..62016BC6  9 B */
void __stdcall _NLG_Notify1(int a1)
{
  JUMPOUT(0x62016BD0);
}

/* ===== __NLG_Notify ===== */
/* 62016BC6..62016BDE  24 B */
int __userpurge _NLG_Notify@<eax>(int result@<eax>, int a2@<ebp>, int a3)
{
  dword_6202CE30[2] = *(_DWORD *)(a2 + 8);
  dword_6202CE30[1] = result;
  dword_6202CE30[3] = a2;
  return result;
}

/* ===== _atol ===== */
/* 62016BDE..62016C69  139 B */
int __cdecl atol(const char *String)
{
  int v3; // esi
  const char *v4; // edi
  int v5; // ebp
  int v6; // ebx
  int result; // eax

  while ( cbMultiByte <= 1
        ? *((_BYTE *)off_6202D294 + 2 * *(unsigned __int8 *)String) & 8
        : _isctype(*(unsigned __int8 *)String, 8) )
    ++String;
  v3 = *(unsigned __int8 *)String;
  v4 = String + 1;
  v5 = v3;
  if ( v3 == 45 || v3 == 43 )
    v3 = *(unsigned __int8 *)v4++;
  v6 = 0;
  while ( cbMultiByte <= 1 ? *((_BYTE *)off_6202D294 + 2 * v3) & 4 : _isctype(v3, 4) )
  {
    v6 = v3 + 10 * v6 - 48;
    v3 = *(unsigned __int8 *)v4++;
  }
  result = v6;
  if ( v5 == 45 )
    return -v6;
  return result;
}

/* ===== __atoi64 ===== */
/* 62016C74..62016D2E  186 B */
__int64 __cdecl _atoi64(const char *String)
{
  int v3; // esi
  const char *v4; // edi
  unsigned int v5; // ebx
  unsigned int v6; // ebp
  unsigned __int64 v8; // kr00_8
  __int64 result; // rax
  int v10; // [esp+10h] [ebp-4h]

  while ( cbMultiByte <= 1
        ? *((_BYTE *)off_6202D294 + 2 * *(unsigned __int8 *)String) & 8
        : _isctype(*(unsigned __int8 *)String, 8) )
    ++String;
  v3 = *(unsigned __int8 *)String;
  v4 = String + 1;
  v10 = v3;
  if ( v3 == 45 || v3 == 43 )
    v3 = *(unsigned __int8 *)v4++;
  v5 = 0;
  v6 = 0;
  while ( cbMultiByte <= 1 ? *((_BYTE *)off_6202D294 + 2 * v3) & 4 : _isctype(v3, 4) )
  {
    v8 = 10 * __PAIR64__(v6, v5) + v3 - 48;
    v6 = HIDWORD(v8);
    v5 = v8;
    v3 = *(unsigned __int8 *)v4++;
  }
  LODWORD(result) = v5;
  if ( v10 == 45 )
    return -__SPAIR64__(v6, v5);
  HIDWORD(result) = v6;
  return result;
}

/* ===== _strtol ===== */
/* 62016D2E..62016D45  23 B */
int __cdecl strtol(const char *String, char **EndPtr, int Radix)
{
  return strtoxl(String, EndPtr, Radix, 0);
}

/* ===== _strtoxl ===== */
/* 62016D45..62016F4A  517 B */
int __cdecl strtoxl(unsigned __int8 *a1, unsigned __int8 **a2, int a3, int a4)
{
  unsigned __int8 v4; // bl
  unsigned __int8 *i; // esi
  int v7; // eax
  unsigned int v8; // ecx
  int v9; // eax
  unsigned __int8 *v10; // eax
  unsigned int v12; // [esp+Ch] [ebp-Ch]
  unsigned int v13; // [esp+10h] [ebp-8h]
  unsigned __int8 *v14; // [esp+14h] [ebp-4h]
  unsigned __int8 *v15; // [esp+14h] [ebp-4h]

  v13 = 0;
  v4 = *a1;
  for ( i = a1 + 1; cbMultiByte <= 1 ? *((_BYTE *)off_6202D294 + 2 * v4) & 8 : _isctype(v4, 8); ++i )
    v4 = *i;
  v14 = i;
  if ( v4 == 45 )
  {
    a4 |= 2u;
LABEL_10:
    v4 = *i++;
    v14 = i;
    goto LABEL_11;
  }
  if ( v4 == 43 )
    goto LABEL_10;
LABEL_11:
  if ( a3 >= 0 && a3 != 1 && a3 <= 36 )
  {
    if ( !a3 )
    {
      if ( v4 != 48 )
      {
        a3 = 10;
LABEL_26:
        v12 = 0xFFFFFFFF / a3;
        while ( 1 )
        {
          if ( cbMultiByte <= 1 )
            v7 = *((_BYTE *)off_6202D294 + 2 * v4) & 4;
          else
            v7 = _isctype(v4, 4);
          if ( v7 )
          {
            v8 = (char)v4 - 48;
          }
          else
          {
            if ( cbMultiByte <= 1 )
              v9 = *((_WORD *)off_6202D294 + v4) & 0x103;
            else
              v9 = _isctype(v4, 259);
            if ( !v9 )
            {
LABEL_44:
              v15 = v14 - 1;
              if ( (a4 & 8) != 0 )
              {
                if ( (a4 & 4) != 0
                  || (a4 & 1) == 0 && ((a4 & 2) != 0 && v13 > 0x80000000 || (a4 & 2) == 0 && v13 > 0x7FFFFFFF) )
                {
                  *_errno() = 34;
                  if ( (a4 & 1) != 0 )
                    v13 = -1;
                  else
                    v13 = ((a4 & 2) != 0) + 0x7FFFFFFF;
                }
              }
              else
              {
                if ( a2 )
                  v15 = a1;
                v13 = 0;
              }
              if ( a2 )
                *a2 = v15;
              if ( (a4 & 2) != 0 )
                return -v13;
              return v13;
            }
            v8 = toupper((char)v4) - 55;
          }
          if ( v8 >= a3 )
            goto LABEL_44;
          a4 |= 8u;
          if ( v13 < v12 || v13 == v12 && v8 <= 0xFFFFFFFF % a3 )
            v13 = v8 + a3 * v13;
          else
            a4 |= 4u;
          v10 = v14++;
          v4 = *v10;
        }
      }
      if ( *i != 120 && *i != 88 )
      {
        a3 = 8;
        goto LABEL_26;
      }
      a3 = 16;
    }
    if ( a3 == 16 && v4 == 48 && (*i == 120 || *i == 88) )
    {
      v4 = i[1];
      v14 = i + 2;
    }
    goto LABEL_26;
  }
  if ( a2 )
    *a2 = a1;
  return 0;
}

/* ===== _strtoul ===== */
/* 62016F4A..62016F61  23 B */
unsigned int __cdecl strtoul(const char *String, char **EndPtr, int Radix)
{
  return strtoxl((unsigned __int8 *)String, (unsigned __int8 **)EndPtr, Radix, 1);
}

/* ===== __dosmaperr ===== */
/* 62016F61..62016FD4  115 B */
int *__cdecl _dosmaperr(unsigned int a1)
{
  int v1; // esi
  int *v2; // eax
  int *result; // eax

  v1 = 0;
  *__doserrno() = a1;
  v2 = &dword_6202CE40;
  do
  {
    if ( a1 == *v2 )
    {
      result = _errno();
      *result = dword_6202CE44[2 * v1];
      return result;
    }
    v2 += 2;
    ++v1;
  }
  while ( (int)v2 < (int)dword_6202CFA8 );
  if ( a1 < 0x13 || a1 > 0x24 )
  {
    if ( a1 < 0xBC || a1 > 0xCA )
    {
      result = _errno();
      *result = 22;
    }
    else
    {
      result = _errno();
      *result = 8;
    }
  }
  else
  {
    result = _errno();
    *result = 13;
  }
  return result;
}

/* ===== __errno ===== */
/* 62016FD4..62016FDD  9 B */
/* 反编译返回空 */

/* ===== ___doserrno ===== */
/* 62016FDD..62016FE6  9 B */
/* 反编译返回空 */

/* ===== __onexit ===== */
/* 62016FE6..62017064  126 B */
_onexit_t __cdecl _onexit(_onexit_t Func)
{
  unsigned int v1; // eax
  _onexit_t *v2; // ecx
  int v3; // eax
  char *v4; // eax
  int (__cdecl *v5)(); // esi
  int v6; // ecx

  _lockexit();
  v1 = sub_62019EF6(dword_62031E90);
  v2 = (_onexit_t *)dword_62031E8C;
  if ( v1 >= dword_62031E8C - (int)dword_62031E90 + 4 )
    goto LABEL_5;
  v3 = sub_62019EF6(dword_62031E90);
  v4 = (char *)sub_62019BC7((LPVOID)dword_62031E90, v3 + 16);
  if ( v4 )
  {
    v6 = dword_62031E8C - (_DWORD)dword_62031E90;
    dword_62031E90 = v4;
    v2 = (_onexit_t *)&v4[4 * (v6 >> 2)];
    dword_62031E8C = (int)v2;
LABEL_5:
    *v2 = Func;
    dword_62031E8C += 4;
    v5 = Func;
    goto LABEL_6;
  }
  v5 = 0;
LABEL_6:
  _unlockexit();
  return v5;
}

/* ===== _atexit ===== */
/* 62017064..62017076  18 B */
int __cdecl atexit(void (__cdecl *Func)())
{
  return (_onexit((_onexit_t)Func) != 0) - 1;
}

/* ===== ___onexitinit ===== */
/* 62017076..620170A5  47 B */
LPCVOID __onexitinit()
{
  _DWORD *v0; // eax
  LPCVOID result; // eax

  v0 = malloc(0x80u);
  dword_62031E90 = v0;
  if ( !v0 )
    _amsg_exit(0x18u);
  *v0 = 0;
  result = dword_62031E90;
  dword_62031E8C = (int)dword_62031E90;
  return result;
}

/* ===== __mbsrchr ===== */
/* 620170A5..62017117  114 B */
unsigned __int8 *__cdecl _mbsrchr(const unsigned __int8 *String, unsigned int C)
{
  unsigned __int8 *v2; // esi
  const unsigned __int8 *v4; // ecx
  unsigned __int8 v5; // dl
  int v6; // eax
  bool v7; // zf

  v2 = 0;
  if ( !dword_62030C5C )
    return (unsigned __int8 *)strrchr((const char *)String, C);
  _lock(25);
  v4 = String;
  do
  {
    v5 = *v4;
    v6 = *v4;
    if ( (byte_62030D61[(unsigned __int8)v6] & 4) != 0 )
    {
      v5 = *++v4;
      if ( v5 )
      {
        if ( C == (v5 | (v6 << 8)) )
          v2 = (unsigned __int8 *)(v4 - 1);
        goto LABEL_12;
      }
      v7 = v2 == 0;
    }
    else
    {
      v7 = C == v6;
    }
    if ( v7 )
      v2 = (unsigned __int8 *)v4;
LABEL_12:
    ++v4;
  }
  while ( v5 );
  _unlock(25);
  return v2;
}

/* ===== _memcpy ===== */
/* 62017120..62017455  821 B */
void *__cdecl memcpy(void *a1, const void *Src, size_t Size)
{
  char *v3; // esi
  char *v4; // edi
  size_t v5; // ecx
  void *result; // eax
  char *v7; // esi
  char *v8; // edi
  size_t v9; // ecx

  v3 = (char *)Src;
  v4 = (char *)a1;
  if ( a1 > Src && a1 < (char *)Src + Size )
  {
    v7 = (char *)Src + Size - 4;
    v8 = (char *)a1 + Size - 4;
    if ( ((unsigned __int8)v8 & 3) == 0 )
    {
      v9 = Size >> 2;
      if ( Size >> 2 >= 8 )
      {
        while ( v9 )
        {
          *(_DWORD *)v8 = *(_DWORD *)v7;
          v7 -= 4;
          v8 -= 4;
          --v9;
        }
        switch ( Size & 3 )
        {
          case 0u:
            goto TrailDown0;
          case 1u:
            goto TrailDown1;
          case 2u:
            goto TrailDown2;
          case 3u:
            goto TrailDown3;
        }
      }
      switch ( Size & 3 )
      {
        case 0u:
          goto TrailDown0;
        case 1u:
          goto TrailDown1;
        case 2u:
          goto TrailDown2;
        case 3u:
          goto TrailDown3;
      }
    }
    switch ( Size )
    {
      case 0u:
TrailDown0:
        result = a1;
        break;
      case 1u:
TrailDown1:
        v8[3] = v7[3];
        result = a1;
        break;
      case 2u:
TrailDown2:
        v8[3] = v7[3];
        v8[2] = v7[2];
        result = a1;
        break;
      case 3u:
TrailDown3:
        v8[3] = v7[3];
        v8[2] = v7[2];
        v8[1] = v7[1];
        result = a1;
        break;
      default:
        __asm { jmp     dword ptr ds:(loc_62017304+4)[eax*4]; Indirect Near Jump }
        return result;
    }
  }
  else
  {
    if ( ((unsigned __int8)a1 & 3) != 0 )
    {
      if ( Size >= 4 )
        __asm { jmp     dword ptr ds:(loc_6201717C+4)[eax*4]; Indirect Near Jump }
      __asm { jmp     dword ptr ds:TrailUp0[ecx*4]; jumptable 62017155 case 0 }
    }
    v5 = Size >> 2;
    switch ( v5 )
    {
      case 0u:
        goto UnwindUp0;
      case 1u:
        goto UnwindUp1;
      case 2u:
        goto UnwindUp2;
      case 3u:
        goto UnwindUp3;
      case 4u:
        goto UnwindUp4;
      case 5u:
        goto UnwindUp5;
      case 6u:
        goto UnwindUp6;
      case 7u:
        *((_DWORD *)a1 + v5 - 7) = *((_DWORD *)Src + v5 - 7);
UnwindUp6:
        *((_DWORD *)a1 + v5 - 6) = *((_DWORD *)Src + v5 - 6);
UnwindUp5:
        *((_DWORD *)a1 + v5 - 5) = *((_DWORD *)Src + v5 - 5);
UnwindUp4:
        *((_DWORD *)a1 + v5 - 4) = *((_DWORD *)Src + v5 - 4);
UnwindUp3:
        *((_DWORD *)a1 + v5 - 3) = *((_DWORD *)Src + v5 - 3);
UnwindUp2:
        *((_DWORD *)a1 + v5 - 2) = *((_DWORD *)Src + v5 - 2);
UnwindUp1:
        *((_DWORD *)a1 + v5 - 1) = *((_DWORD *)Src + v5 - 1);
        v3 = (char *)Src + 4 * v5;
        v4 = (char *)a1 + 4 * v5;
UnwindUp0:
        switch ( Size & 3 )
        {
          case 0u:
            goto TrailUp0;
          case 1u:
            goto TrailUp1;
          case 2u:
            goto TrailUp2;
          case 3u:
            goto TrailUp3;
        }
      default:
        qmemcpy(a1, Src, 4 * v5);
        v3 = (char *)Src + 4 * v5;
        v4 = (char *)a1 + 4 * v5;
        switch ( Size & 3 )
        {
          case 0u:
TrailUp0:
            result = a1;
            break;
          case 1u:
TrailUp1:
            *v4 = *v3;
            result = a1;
            break;
          case 2u:
TrailUp2:
            *v4 = *v3;
            v4[1] = v3[1];
            result = a1;
            break;
          case 3u:
TrailUp3:
            *v4 = *v3;
            v4[1] = v3[1];
            v4[2] = v3[2];
            result = a1;
            break;
        }
        break;
    }
  }
  return result;
}

/* ===== sub_62017455 ===== */
/* 62017455..6201753E  233 B */
void __cdecl sub_62017455(LPVOID lpMem)
{
  int block; // eax
  bool v2; // zf
  int v3; // eax
  int v4; // [esp+Ch] [ebp-28h] BYREF
  int v5; // [esp+10h] [ebp-24h]
  int v6; // [esp+14h] [ebp-20h] BYREF
  int v7; // [esp+18h] [ebp-1Ch]
  CPPEH_RECORD ms_exc; // [esp+1Ch] [ebp-18h]

  if ( lpMem )
  {
    if ( dword_62030C48 == 3 )
    {
      _lock(9);
      ms_exc.registration.TryLevel = 0;
      block = __sbh_find_block(lpMem);
      v7 = block;
      if ( block )
        sub_6201A8F6(block, lpMem);
      ms_exc.registration.TryLevel = -1;
      _unlock(9);
      v2 = v7 == 0;
    }
    else
    {
      if ( dword_62030C48 != 2 )
      {
LABEL_11:
        HeapFree(hHeap, 0, lpMem);
        return;
      }
      _lock(9);
      ms_exc.registration.TryLevel = 1;
      v3 = sub_6201BA48(lpMem, &v4, &v6);
      v5 = v3;
      if ( v3 )
        sub_6201BA9F(v4, v6, v3);
      ms_exc.registration.TryLevel = -1;
      _unlock(9);
      v2 = v5 == 0;
    }
    if ( !v2 )
      return;
    goto LABEL_11;
  }
}

/* ===== __beginthreadex ===== */
/* 6201753E..620175A9  107 B */
uintptr_t __cdecl _beginthreadex(
        void *Security,
        unsigned int StackSize,
        _beginthreadex_proc_type StartAddress,
        void *ArgList,
        unsigned int InitFlag,
        unsigned int *ThrdAddr)
{
  DWORD LastError; // edi
  _DWORD *v7; // eax
  _DWORD *v8; // esi
  uintptr_t result; // eax

  LastError = 0;
  v7 = (_DWORD *)sub_62018578(1, 116);
  v8 = v7;
  if ( v7 )
  {
    _initptd(v7);
    v8[1] = -1;
    v8[18] = StartAddress;
    v8[19] = ArgList;
    result = (uintptr_t)CreateThread((LPSECURITY_ATTRIBUTES)Security, StackSize, _threadstartex, v8, InitFlag, ThrdAddr);
    if ( result )
      return result;
    LastError = GetLastError();
  }
  sub_62017455(v8);
  if ( LastError )
    _dosmaperr(LastError);
  return 0;
}

/* ===== __threadstartex@4 ===== */
/* 620175A9..6201760E  101 B */
void __stdcall __noreturn _threadstartex(DWORD *lpThreadParameter)
{
  unsigned int v1; // eax
  int v2; // [esp+0h] [ebp-28h]

  if ( !TlsSetValue(dwTlsIndex, lpThreadParameter) )
    _amsg_exit(0x10u);
  *lpThreadParameter = GetCurrentThreadId();
  if ( off_6202CFBC )
    off_6202CFBC();
  v1 = ((int (__stdcall *)(DWORD, int))lpThreadParameter[18])(lpThreadParameter[19], v2);
  _endthreadex(v1);
}

/* ===== __endthreadex ===== */
/* 62017645..62017675  48 B */
/* 反编译返回空 */

/* ===== __fpmath ===== */
/* 62017677..6201768E  23 B */
int _fpmath()
{
  int result; // eax

  _cfltcvt_init();
  dword_62030788 = _ms_p5_mp_test_fdiv();
  result = _setdefaultprecision();
  __asm { fnclex; Clear Exceptions (no wait) }
  return result;
}

/* ===== nullsub_4 ===== */
/* 6201768E..6201768F  1 B */
void nullsub_4()
{
  ;
}

/* ===== __cfltcvt_init ===== */
/* 6201768F..620176C7  56 B */
int (__cdecl *_cfltcvt_init())(int, void *Src, int, size_t Size, int)
{
  int (__cdecl *result)(int, void *, int, size_t, int); // eax

  result = _cfltcvt;
  off_6202F72C[0] = (void (__noreturn *)())_cropzeros;
  off_6202F728[0] = (void (__noreturn *)())_cfltcvt;
  off_6202F730[0] = (void (__noreturn *)())_fassign;
  off_6202F734[0] = (void (__noreturn *)())_forcdecpt;
  off_6202F738[0] = (void (__noreturn *)())_positive;
  off_6202F73C = (void (__noreturn *)())_cfltcvt;
  return result;
}

/* ===== sub_620176C7 ===== */
/* 620176C7..620176D7  16 B */
int __cdecl sub_620176C7(int a1)
{
  int result; // eax

  result = dword_62030784;
  dword_62030784 = a1;
  return result;
}

/* ===== __ftol ===== */
/* 620176D8..620176FF  39 B */
__int64 __usercall _ftol@<edx:eax>(double a1@<st0>)
{
  return (__int64)a1;
}

/* ===== _malloc ===== */
/* 620176FF..62017711  18 B */
void *__cdecl malloc(size_t Size)
{
  return (void *)_nh_malloc(Size, dword_62030850);
}

/* ===== __nh_malloc ===== */
/* 62017711..6201773D  44 B */
int __cdecl _nh_malloc(size_t Size, int a2)
{
  int result; // eax

  if ( Size > 0xFFFFFFE0 )
    return 0;
  while ( 1 )
  {
    result = sub_6201773D(Size);
    if ( result || !a2 )
      break;
    if ( !_callnewh(Size) )
      return 0;
  }
  return result;
}

/* ===== sub_6201773D ===== */
/* 6201773D..62017839  252 B */
LPVOID __cdecl sub_6201773D(unsigned int a1)
{
  LPVOID result; // eax
  SIZE_T v2; // esi
  int v3; // eax
  SIZE_T v4; // eax
  void *v5; // [esp+Ch] [ebp-1Ch]
  void *v6; // [esp+Ch] [ebp-1Ch]

  if ( dword_62030C48 == 3 )
  {
    if ( a1 <= dword_62030C40 )
    {
      _lock(9);
      v5 = (void *)__sbh_alloc_block(a1);
      _unlock(9);
      result = v5;
      if ( v5 )
        return result;
    }
    goto LABEL_12;
  }
  if ( dword_62030C48 != 2 )
  {
LABEL_12:
    v3 = a1;
    if ( !a1 )
      v3 = 1;
    v4 = v3 + 15;
    LOBYTE(v4) = v4 & 0xF0;
    return HeapAlloc(hHeap, 0, v4);
  }
  if ( a1 )
    v2 = (a1 + 15) & 0xFFFFFFF0;
  else
    v2 = 16;
  if ( v2 > dword_6202F69C )
    return HeapAlloc(hHeap, 0, v2);
  _lock(9);
  v6 = (void *)sub_6201BAE4(v2 >> 4);
  _unlock(9);
  result = v6;
  if ( !v6 )
    return HeapAlloc(hHeap, 0, v2);
  return result;
}

/* ===== _div ===== */
/* 62017839..6201785E  37 B */
div_t __cdecl div(int Numerator, int Denominator)
{
  int v2; // ecx
  div_t result; // rax

  v2 = Numerator / Denominator;
  result.rem = Numerator % Denominator;
  if ( Numerator < 0 && result.rem > 0 )
  {
    ++v2;
    result.rem -= Denominator;
  }
  result.quot = v2;
  return result;
}

/* ===== _ftell ===== */
/* 6201785E..62017880  34 B */
int __cdecl ftell(FILE *Stream)
{
  int v1; // edi

  _lock_file(Stream);
  v1 = _ftell_lk(Stream);
  _unlock_file(Stream);
  return v1;
}

/* ===== __ftell_lk ===== */
/* 62017880..620179E1  353 B */
int __cdecl _ftell_lk(int a1)
{
  int v2; // esi
  int v3; // eax
  int v4; // ecx
  unsigned int v6; // eax
  int v7; // edx
  _BYTE *i; // ecx
  int v9; // ecx
  int *v10; // ebx
  int v11; // esi
  _BYTE *v12; // eax
  _BYTE *v13; // ecx
  bool v14; // zf
  int v15; // eax
  int v16; // ecx
  int FileHandle; // [esp+Ch] [ebp-Ch]
  int v18; // [esp+10h] [ebp-8h]
  int Offset; // [esp+14h] [ebp-4h]
  unsigned int v20; // [esp+20h] [ebp+8h]

  v2 = *(_DWORD *)(a1 + 16);
  FileHandle = v2;
  if ( *(int *)(a1 + 4) < 0 )
    *(_DWORD *)(a1 + 4) = 0;
  v3 = _lseek(v2, 0, 1);
  Offset = v3;
  if ( v3 < 0 )
    return -1;
  v4 = *(_DWORD *)(a1 + 12);
  if ( (v4 & 0x108) == 0 )
    return v3 - *(_DWORD *)(a1 + 4);
  v6 = *(_DWORD *)a1;
  v7 = *(_DWORD *)(a1 + 8);
  v18 = *(_DWORD *)a1 - v7;
  if ( (v4 & 3) != 0 )
  {
    if ( *(char *)(dword_62030B20[v2 >> 5] + 36 * (v2 & 0x1F) + 4) < 0 )
    {
      for ( i = *(_BYTE **)(a1 + 8); (unsigned int)i < v6; ++i )
      {
        if ( *i == 10 )
          ++v18;
      }
    }
    goto LABEL_16;
  }
  if ( (v4 & 0x80u) == 0 )
  {
    *_errno() = 22;
    return -1;
  }
LABEL_16:
  if ( !Offset )
    return v18;
  if ( (*(_BYTE *)(a1 + 12) & 1) != 0 )
  {
    v9 = *(_DWORD *)(a1 + 4);
    if ( v9 )
    {
      v20 = v9 + v6 - v7;
      v10 = &dword_62030B20[v2 >> 5];
      v11 = 36 * (v2 & 0x1F);
      if ( *(char *)(v11 + *v10 + 4) < 0 )
      {
        if ( _lseek(FileHandle, 0, 2) == Offset )
        {
          v12 = *(_BYTE **)(a1 + 8);
          v13 = &v12[v20];
          while ( v12 < v13 )
          {
            if ( *v12 == 10 )
              ++v20;
            ++v12;
          }
          v14 = (*(_BYTE *)(a1 + 13) & 0x20) == 0;
        }
        else
        {
          _lseek(FileHandle, Offset, 0);
          v15 = 512;
          if ( v20 > 0x200 || (v16 = *(_DWORD *)(a1 + 12), (v16 & 8) == 0) || (v16 & 0x400) != 0 )
            v15 = *(_DWORD *)(a1 + 24);
          v20 = v15;
          v14 = (*(_BYTE *)(v11 + *v10 + 4) & 4) == 0;
        }
        if ( !v14 )
          ++v20;
      }
      Offset -= v20;
    }
    else
    {
      v18 = 0;
    }
  }
  return Offset + v18;
}

/* ===== __fdopen ===== */
/* 620179E1..62017AD4  243 B */
FILE *__cdecl _fdopen(int FileHandle, const char *Mode)
{
  int v2; // esi
  const char *v3; // ecx
  char v4; // al
  int v5; // edi
  int v6; // edx
  char v7; // al
  int v8; // eax
  int v9; // eax
  int v10; // eax
  int v11; // eax
  int v12; // eax
  int Modea; // [esp+14h] [ebp+Ch]

  if ( FileHandle >= uNumber )
    return 0;
  if ( (*(_BYTE *)(dword_62030B20[FileHandle >> 5] + 36 * (FileHandle & 0x1F) + 4) & 1) == 0 )
    return 0;
  v2 = _getstream();
  if ( !v2 )
    return 0;
  v3 = Mode;
  v4 = *Mode;
  if ( *Mode == 97 )
    goto LABEL_9;
  if ( v4 != 114 )
  {
    if ( v4 != 119 )
    {
      v2 = 0;
      goto LABEL_29;
    }
LABEL_9:
    *(_DWORD *)(v2 + 12) = 2;
    goto LABEL_10;
  }
  *(_DWORD *)(v2 + 12) = 1;
LABEL_10:
  v5 = 0;
  v6 = 1;
  Modea = 0;
  *(_DWORD *)(v2 + 12) |= dword_62030858;
  while ( 1 )
  {
    v7 = *++v3;
    if ( !v7 || !v6 )
      break;
    v8 = v7 - 43;
    if ( v8 )
    {
      v9 = v8 - 55;
      if ( !v9 )
        goto LABEL_23;
      v10 = v9 - 1;
      if ( v10 )
      {
        v11 = v10 - 11;
        if ( v11 )
        {
          if ( v11 == 6 )
          {
LABEL_23:
            if ( Modea )
              goto LABEL_26;
            Modea = 1;
          }
          else
          {
LABEL_26:
            v6 = 0;
          }
        }
        else
        {
          if ( v5 )
            goto LABEL_26;
          *(_BYTE *)(v2 + 13) &= ~0x40u;
          v5 = 1;
        }
      }
      else
      {
        if ( v5 )
          goto LABEL_26;
        *(_BYTE *)(v2 + 13) |= 0x40u;
        v5 = 1;
      }
    }
    else
    {
      v12 = *(_DWORD *)(v2 + 12);
      if ( (v12 & 0x80u) != 0 )
        goto LABEL_26;
      LOBYTE(v12) = v12 & 0x7C | 0x80;
      *(_DWORD *)(v2 + 12) = v12;
    }
  }
  ++dword_620307D0;
  *(_DWORD *)(v2 + 16) = FileHandle;
LABEL_29:
  _unlock_file((FILE *)v2);
  return (FILE *)v2;
}

/* ===== __fsopen ===== */
/* 62017AD4..62017B05  49 B */
FILE *__cdecl _fsopen(const char *FileName, const char *Mode, int ShFlag)
{
  FILE *result; // eax
  FILE *v4; // esi
  FILE *v5; // edi

  result = (FILE *)_getstream();
  v4 = result;
  if ( result )
  {
    v5 = (FILE *)_openfile((char *)FileName, (int)Mode, ShFlag, (int)result);
    _unlock_file(v4);
    return v5;
  }
  return result;
}

/* ===== _fopen ===== */
/* 62017B05..62017B18  19 B */
FILE *__cdecl fopen(const char *FileName, const char *Mode)
{
  return _fsopen(FileName, Mode, 64);
}

/* ===== _sprintf ===== */
/* 62017B18..62017B6A  82 B */
int sprintf(char *const Buffer, const char *const Format, ...)
{
  int v2; // eax
  bool v3; // sf
  int v4; // esi
  FILE File; // [esp+4h] [ebp-20h] BYREF
  va_list va; // [esp+34h] [ebp+10h] BYREF

  va_start(va, Format);
  File._base = Buffer;
  File._ptr = Buffer;
  File._flag = 66;
  File._cnt = 0x7FFFFFFF;
  v2 = _output(&File, (int)Format, (int)va);
  v3 = --File._cnt < 0;
  v4 = v2;
  if ( v3 )
    _flsbuf(0, &File);
  else
    *File._ptr = 0;
  return v4;
}

/* ===== sub_62017B6A ===== */
/* 62017B6A..62017B99  47 B */
size_t __cdecl sub_62017B6A(void *Buffer, size_t ElementSize, size_t ElementCount, FILE *Stream)
{
  size_t v4; // esi

  _lock_file(Stream);
  v4 = fwrite(Buffer, ElementSize, ElementCount, Stream);
  _unlock_file(Stream);
  return v4;
}

/* ===== _fwrite ===== */
/* 62017B99..62017CA3  266 B */
size_t __cdecl fwrite(const void *Buffer, size_t ElementSize, size_t ElementCount, FILE *Stream)
{
  size_t v4; // edi
  size_t v5; // ebx
  unsigned int cnt; // eax
  size_t v9; // edi
  unsigned int v10; // edi
  unsigned int v11; // eax
  size_t v12; // eax
  int Streama; // [esp+24h] [ebp+14h]

  v4 = ElementCount * ElementSize;
  v5 = ElementCount * ElementSize;
  if ( !(ElementCount * ElementSize) )
    return 0;
  if ( (Stream->_flag & 0x10C) != 0 )
    Streama = Stream->_bufsiz;
  else
    Streama = 4096;
  while ( 1 )
  {
    if ( (Stream->_flag & 0x108) != 0 )
    {
      cnt = Stream->_cnt;
      if ( cnt )
      {
        v9 = v5;
        if ( v5 >= cnt )
          v9 = Stream->_cnt;
        memcpy_0(Stream->_ptr, Buffer, v9);
        Stream->_cnt -= v9;
        Stream->_ptr += v9;
        v5 -= v9;
        Buffer = (char *)Buffer + v9;
LABEL_19:
        v4 = ElementCount * ElementSize;
        goto LABEL_23;
      }
    }
    if ( v5 >= Streama )
      break;
    if ( _flsbuf(*(char *)Buffer, Stream) == -1 )
      goto LABEL_26;
    Buffer = (char *)Buffer + 1;
    --v5;
    Streama = Stream->_bufsiz;
    if ( Streama <= 0 )
      Streama = 1;
LABEL_23:
    if ( !v5 )
      return ElementCount;
  }
  if ( (Stream->_flag & 0x108) == 0 || !_flush(Stream) )
  {
    if ( Streama )
      v10 = v5 - v5 % Streama;
    else
      v10 = v5;
    v11 = _write(Stream->_file, Buffer, v10);
    if ( v11 == -1 || (Buffer = (char *)Buffer + v11, v5 -= v11, v11 < v10) )
    {
      Stream->_flag |= 0x20u;
      v12 = ElementCount * ElementSize;
      return (v12 - v5) / ElementSize;
    }
    goto LABEL_19;
  }
LABEL_26:
  v12 = v4;
  return (v12 - v5) / ElementSize;
}

/* ===== _fclose ===== */
/* 62017CA3..62017CD4  49 B */
int __cdecl fclose(FILE *Stream)
{
  int v1; // edi

  v1 = -1;
  if ( (Stream->_flag & 0x40) != 0 )
  {
    Stream->_flag = 0;
  }
  else
  {
    _lock_file(Stream);
    v1 = _fclose_lk(Stream);
    _unlock_file(Stream);
  }
  return v1;
}

/* ===== __fclose_lk ===== */
/* 62017CD4..62017D20  76 B */
int __cdecl _fclose_lk(int a1)
{
  int v1; // edi

  v1 = -1;
  if ( (*(_BYTE *)(a1 + 12) & 0x83) != 0 )
  {
    v1 = _flush(a1);
    _freebuf(a1);
    if ( _close(*(_DWORD *)(a1 + 16)) >= 0 )
    {
      if ( *(_DWORD *)(a1 + 28) )
      {
        sub_62017455(*(LPVOID *)(a1 + 28));
        *(_DWORD *)(a1 + 28) = 0;
      }
    }
    else
    {
      v1 = -1;
    }
  }
  *(_DWORD *)(a1 + 12) = 0;
  return v1;
}

/* ===== sub_62017D20 ===== */
/* 62017D20..62017D4F  47 B */
size_t __cdecl sub_62017D20(void *Buffer, size_t ElementSize, size_t ElementCount, FILE *Stream)
{
  size_t v4; // esi

  _lock_file(Stream);
  v4 = fread(Buffer, ElementSize, ElementCount, Stream);
  _unlock_file(Stream);
  return v4;
}

/* ===== _fread ===== */
/* 62017D4F..62017E37  232 B */
size_t __cdecl fread(void *Buffer, size_t ElementSize, size_t ElementCount, FILE *Stream)
{
  size_t v4; // edi
  size_t v6; // ecx
  unsigned int cnt; // eax
  size_t v10; // edi
  unsigned int v11; // eax
  int v12; // eax
  int v13; // eax
  size_t Buffera; // [esp+18h] [ebp+8h]
  unsigned int Streama; // [esp+24h] [ebp+14h]

  v4 = ElementCount * ElementSize;
  v6 = ElementCount * ElementSize;
  Buffera = ElementCount * ElementSize;
  if ( !(ElementCount * ElementSize) )
    return 0;
  if ( (Stream->_flag & 0x10C) != 0 )
    Streama = Stream->_bufsiz;
  else
    Streama = 4096;
  while ( 1 )
  {
    if ( (Stream->_flag & 0x10C) != 0 )
    {
      cnt = Stream->_cnt;
      if ( cnt )
      {
        v10 = v6;
        if ( v6 >= cnt )
          v10 = Stream->_cnt;
        memcpy_0(Buffer, Stream->_ptr, v10);
        Buffera -= v10;
        Stream->_cnt -= v10;
        Stream->_ptr += v10;
        Buffer = (char *)Buffer + v10;
        v4 = ElementCount * ElementSize;
        goto LABEL_20;
      }
    }
    if ( v6 >= Streama )
      break;
    v13 = _filbuf(Stream);
    if ( v13 == -1 )
      return (v4 - Buffera) / ElementSize;
    *(_BYTE *)Buffer = v13;
    Buffer = (char *)Buffer + 1;
    --Buffera;
    Streama = Stream->_bufsiz;
LABEL_20:
    if ( !Buffera )
      return ElementCount;
    v6 = Buffera;
  }
  v11 = v6;
  if ( Streama )
    v11 = v6 - v6 % Streama;
  v12 = _read(Stream->_file, Buffer, v11);
  if ( !v12 )
  {
    Stream->_flag |= 0x10u;
    return (v4 - Buffera) / ElementSize;
  }
  if ( v12 != -1 )
  {
    Buffera -= v12;
    Buffer = (char *)Buffer + v12;
    goto LABEL_20;
  }
  Stream->_flag |= 0x20u;
  return (v4 - Buffera) / ElementSize;
}

/* ===== _vsprintf ===== */
/* 62017E37..62017E88  81 B */
int __cdecl vsprintf(char *const Buffer, const char *const Format, va_list ArgList)
{
  int v3; // eax
  bool v4; // sf
  int v5; // esi
  FILE File; // [esp+4h] [ebp-20h] BYREF

  File._base = Buffer;
  File._ptr = Buffer;
  File._flag = 66;
  File._cnt = 0x7FFFFFFF;
  v3 = _output(&File, (int)Format, (int)ArgList);
  v4 = --File._cnt < 0;
  v5 = v3;
  if ( v4 )
    _flsbuf(0, &File);
  else
    *File._ptr = 0;
  return v5;
}

/* ===== __alloca_probe ===== */
/* 62017E90..62017EBF  47 B */
void __usercall _alloca_probe(unsigned int a1@<eax>, char a2)
{
  char *i; // ecx

  for ( i = &a2; a1 >= 0x1000; a1 -= 4096 )
    i -= 4096;
  __asm { retn; Return Near from Procedure }
}

/* ===== _fflush ===== */
/* 62017EBF..62017EEE  47 B */
int __cdecl fflush(FILE *Stream)
{
  int v2; // edi

  if ( !Stream )
    return flsall(0);
  _lock_file(Stream);
  v2 = _fflush_lk(Stream);
  _unlock_file(Stream);
  return v2;
}

/* ===== __fflush_lk ===== */
/* 62017EEE..62017F1C  46 B */
int __cdecl _fflush_lk(int a1)
{
  if ( _flush(a1) )
    return -1;
  if ( (*(_BYTE *)(a1 + 13) & 0x40) != 0 )
    return -(_commit(*(_DWORD *)(a1 + 16)) != 0);
  return 0;
}

/* ===== __flush ===== */
/* 62017F1C..62017F78  92 B */
int __cdecl _flush(_DWORD *a1)
{
  int v1; // ebx
  const void *v2; // eax
  unsigned int v3; // edi
  int v4; // eax
  int v5; // eax

  v1 = 0;
  if ( (a1[3] & 3) == 2 && (a1[3] & 0x108) != 0 )
  {
    v2 = (const void *)a1[2];
    if ( *a1 - (int)v2 > 0 )
    {
      v3 = *a1 - (_DWORD)v2;
      if ( _write(a1[4], v2, v3) == v3 )
      {
        v4 = a1[3];
        if ( (v4 & 0x80u) != 0 )
        {
          LOBYTE(v4) = v4 & 0xFD;
          a1[3] = v4;
        }
      }
      else
      {
        a1[3] |= 0x20u;
        v1 = -1;
      }
    }
  }
  v5 = a1[2];
  a1[1] = 0;
  *a1 = v5;
  return v1;
}

/* ===== sub_62017F78 ===== */
/* 62017F78..62017F81  9 B */
int sub_62017F78()
{
  return flsall(1);
}

/* ===== _flsall ===== */
/* 62017F81..62018025  164 B */
int __cdecl flsall(int a1)
{
  int v1; // ebx
  int v2; // edi
  int i; // esi
  int v4; // eax
  int v5; // eax
  int v6; // ecx
  int result; // eax

  v1 = 0;
  v2 = 0;
  _lock(2);
  for ( i = 0; i < dword_62031E80; ++i )
  {
    v4 = *(_DWORD *)(dword_62030E70 + 4 * i);
    if ( v4 && (*(_BYTE *)(v4 + 12) & 0x83) != 0 )
    {
      _lock_file2(i, *(_DWORD *)(dword_62030E70 + 4 * i));
      v5 = *(_DWORD *)(dword_62030E70 + 4 * i);
      v6 = *(_DWORD *)(v5 + 12);
      if ( (v6 & 0x83) != 0 )
      {
        if ( a1 == 1 )
        {
          if ( _fflush_lk(v5) != -1 )
            ++v1;
        }
        else if ( !a1 && (v6 & 2) != 0 && _fflush_lk(*(_DWORD *)(dword_62030E70 + 4 * i)) == -1 )
        {
          v2 = -1;
        }
      }
      _unlock_file2(i, *(_DWORD *)(dword_62030E70 + 4 * i));
    }
  }
  _unlock(2);
  result = v1;
  if ( a1 != 1 )
    return v2;
  return result;
}

/* ===== _fseek ===== */
/* 62018025..62018051  44 B */
int __cdecl fseek(FILE *Stream, int Offset, int Origin)
{
  int v3; // esi

  _lock_file(Stream);
  v3 = _fseek_lk((int)Stream, Offset, Origin);
  _unlock_file(Stream);
  return v3;
}

/* ===== __fseek_lk ===== */
/* 62018051..620180DE  141 B */
int __cdecl _fseek_lk(_DWORD *a1, int Offset, unsigned int Origin)
{
  int v3; // eax
  int v4; // edi
  int v5; // eax

  v3 = a1[3];
  if ( (v3 & 0x83) != 0 && (v4 = Origin, Origin <= 2) )
  {
    LOBYTE(v3) = v3 & 0xEF;
    a1[3] = v3;
    if ( Origin == 1 )
    {
      Offset += _ftell_lk((int)a1);
      v4 = 0;
    }
    _flush(a1);
    v5 = a1[3];
    if ( (v5 & 0x80u) == 0 )
    {
      if ( (v5 & 1) != 0 && (v5 & 8) != 0 && (v5 & 0x400) == 0 )
        a1[6] = 512;
    }
    else
    {
      LOBYTE(v5) = v5 & 0xFC;
      a1[3] = v5;
    }
    return (_lseek(a1[4], Offset, v4) != -1) - 1;
  }
  else
  {
    *_errno() = 22;
    return -1;
  }
}

/* ===== _rewind ===== */
/* 620180DE..62018142  100 B */
void __cdecl rewind(FILE *Stream)
{
  int file; // edi
  int *v2; // eax
  int flag; // eax

  file = Stream->_file;
  _lock_file(Stream);
  _flush(Stream);
  Stream->_flag &= 0xFFFFFFCF;
  if ( file == -1 )
    v2 = dword_6202F740;
  else
    v2 = (int *)(dword_62030B20[file >> 5] + 36 * (file & 0x1F));
  *((_BYTE *)v2 + 4) &= ~2u;
  flag = Stream->_flag;
  if ( (flag & 0x80u) != 0 )
  {
    LOBYTE(flag) = flag & 0xFC;
    Stream->_flag = flag;
  }
  _lseek(file, 0, 0);
  _unlock_file(Stream);
}

/* ===== _fputc ===== */
/* 62018142..6201817D  59 B */
int __cdecl fputc(int Character, FILE *Stream)
{
  int v3; // edi

  _lock_file(Stream);
  if ( --Stream->_cnt < 0 )
  {
    v3 = _flsbuf(Character, Stream);
  }
  else
  {
    v3 = (unsigned __int8)Character;
    *Stream->_ptr++ = Character;
  }
  _unlock_file(Stream);
  return v3;
}

/* ===== sub_6201817D ===== */
/* 6201817D..6201818D  16 B */
int __cdecl sub_6201817D(int Character, FILE *Stream)
{
  return fputc(Character, Stream);
}

/* ===== _puts ===== */
/* 6201818D..62018205  120 B */
int __cdecl puts(const char *Buffer)
{
  int v1; // ebx
  int v2; // ebp
  size_t v3; // edi

  v1 = -1;
  _lock_file2(1, &File);
  v2 = _stbuf(&File);
  v3 = strlen(Buffer);
  if ( fwrite(Buffer, 1u, v3, &File) == v3 )
  {
    if ( --File._cnt < 0 )
      _flsbuf(10, &File);
    else
      *File._ptr++ = 10;
    v1 = 0;
  }
  _ftbuf(v2, &File);
  _unlock_file2(1, &File);
  return v1;
}

/* ===== __cinit ===== */
/* 62018205..62018232  45 B */
void _cinit()
{
  if ( off_6202CFB8 )
    off_6202CFB8();
  _initterm(&First, &Last);
  _initterm(&dword_6202B000, &dword_6202B01C);
}

/* ===== _exit ===== */
/* 62018232..62018243  17 B */
void __cdecl __noreturn exit(int Code)
{
  doexit(Code, 0, 0);
}

/* ===== __exit ===== */
/* 62018243..62018254  17 B */
void __cdecl __noreturn _exit(int Code)
{
  doexit(Code, 1, 0);
}

/* ===== __cexit ===== */
/* 62018254..62018263  15 B */
void __cdecl _cexit()
{
  doexit(0, 0, 1);
}

/* ===== __c_exit ===== */
/* 62018263..62018272  15 B */
void __cdecl _c_exit()
{
  doexit(0, 1, 1);
}

/* ===== _doexit ===== */
/* 62018272..62018315  163 B */
int __cdecl doexit(UINT uExitCode, int a2, int a3)
{
  HANDLE CurrentProcess; // eax
  void (**v4)(void); // esi

  _lockexit();
  if ( dword_620307CC == 1 )
  {
    CurrentProcess = GetCurrentProcess();
    TerminateProcess(CurrentProcess, uExitCode);
  }
  dword_620307C8 = 1;
  byte_620307C4 = a3;
  if ( !a2 )
  {
    if ( dword_62031E90 )
    {
      v4 = (void (**)(void))(dword_62031E8C - 4);
      if ( dword_62031E8C - 4 >= (unsigned int)dword_62031E90 )
      {
        do
        {
          if ( *v4 )
            (*v4)();
          --v4;
        }
        while ( v4 >= dword_62031E90 );
      }
    }
    _initterm(&dword_6202B038, &dword_6202B040);
  }
  _initterm(&dword_6202B044, &dword_6202B04C);
  if ( !a3 )
  {
    dword_620307CC = 1;
    ExitProcess(uExitCode);
  }
  return _unlockexit();
}

/* ===== __lockexit ===== */
/* 62018317..62018320  9 B */
int _lockexit()
{
  return _lock(13);
}

/* ===== __unlockexit ===== */
/* 62018320..62018329  9 B */
int _unlockexit()
{
  return _unlock(13);
}

/* ===== __initterm ===== */
/* 62018329..62018343  26 B */
void __cdecl _initterm(_PVFV *First, _PVFV *Last)
{
  while ( First < Last )
  {
    if ( *First )
      (*First)();
    ++First;
  }
}

/* ===== sub_62018343 ===== */
/* 62018343..6201837F  60 B */
int __cdecl sub_62018343(FILE *Stream, int a2, int a3)
{
  int v3; // edi
  int v4; // ebx

  _lock_file(Stream);
  v3 = _stbuf(Stream);
  v4 = _output(Stream, a2, (int)&a3);
  _ftbuf(v3, Stream);
  _unlock_file(Stream);
  return v4;
}

/* ===== ___initstdio ===== */
/* 6201837F..62018427  168 B */
int __initstdio()
{
  int v0; // eax
  int v1; // ecx
  int (**v2)[96]; // eax
  int v3; // ecx
  int *v4; // edx
  int result; // eax

  v0 = dword_62031E80;
  if ( !dword_62031E80 )
  {
    v0 = 512;
LABEL_5:
    dword_62031E80 = v0;
    goto LABEL_6;
  }
  if ( dword_62031E80 < 20 )
  {
    v0 = 20;
    goto LABEL_5;
  }
LABEL_6:
  dword_62030E70 = sub_62018578(v0, 4);
  if ( !dword_62030E70 )
  {
    dword_62031E80 = 20;
    dword_62030E70 = sub_62018578(20, 4);
    if ( !dword_62030E70 )
      _amsg_exit(0x1Au);
  }
  v1 = 0;
  v2 = &off_6202CFD0;
  do
  {
    *(_DWORD *)(v1 + dword_62030E70) = v2;
    v2 += 8;
    v1 += 4;
  }
  while ( (int)v2 < (int)&off_6202D250 );
  v3 = 0;
  v4 = dword_6202CFE0;
  do
  {
    result = *(_DWORD *)(dword_62030B20[v3 >> 5] + 36 * (v3 & 0x1F));
    if ( result == -1 || !result )
      *v4 = -1;
    v4 += 8;
    ++v3;
  }
  while ( (int)v4 < (int)dword_6202D040 );
  return result;
}

/* ===== ___endstdio ===== */
/* 62018427..6201843B  20 B */
int __endstdio()
{
  int result; // eax

  result = sub_62017F78();
  if ( byte_620307C4 )
    return _fcloseall();
  return result;
}

/* ===== __lock_file ===== */
/* 6201843B..6201846A  47 B */
void __cdecl _lock_file(FILE *Stream)
{
  if ( Stream < (FILE *)&off_6202CFD0 || Stream > (FILE *)dword_6202D230 )
    EnterCriticalSection((LPCRITICAL_SECTION)&Stream[1]);
  else
    _lock((((char *)Stream - (char *)&off_6202CFD0) >> 5) + 28);
}

/* ===== __lock_file2 ===== */
/* 6201846A..6201848D  35 B */
void __cdecl _lock_file2(int a1, int a2)
{
  if ( a1 >= 20 )
    EnterCriticalSection((LPCRITICAL_SECTION)(a2 + 32));
  else
    _lock(a1 + 28);
}

/* ===== __unlock_file ===== */
/* 6201848D..620184BC  47 B */
void __cdecl _unlock_file(FILE *Stream)
{
  if ( Stream < (FILE *)&off_6202CFD0 || Stream > (FILE *)dword_6202D230 )
    LeaveCriticalSection((LPCRITICAL_SECTION)&Stream[1]);
  else
    _unlock((((char *)Stream - (char *)&off_6202CFD0) >> 5) + 28);
}

/* ===== __unlock_file2 ===== */
/* 620184BC..620184DF  35 B */
void __cdecl _unlock_file2(int a1, int a2)
{
  if ( a1 >= 20 )
    LeaveCriticalSection((LPCRITICAL_SECTION)(a2 + 32));
  else
    _unlock(a1 + 28);
}

/* ===== sub_620184DF ===== */
/* 620184DF..620184F0  17 B */
int __cdecl sub_620184DF(int Character)
{
  return sub_6201817D(Character, &File);
}

/* ===== sub_620184F0 ===== */
/* 620184F0..620184FB  11 B */
int __cdecl sub_620184F0(int Character)
{
  return sub_620184DF(Character);
}

/* ===== sub_620184FB ===== */
/* 620184FB..6201853C  65 B */
int sub_620184FB(const char *a1, ...)
{
  int v1; // edi
  int v2; // ebx
  va_list va; // [esp+14h] [ebp+8h] BYREF

  va_start(va, a1);
  _lock_file2(1, (int)&File);
  v1 = _stbuf(&File);
  v2 = _output(&File, (int)a1, (int)va);
  _ftbuf(v1, &File);
  _unlock_file2(1, (int)&File);
  return v2;
}

/* ===== _fgetc ===== */
/* 6201853C..6201856D  49 B */
int __cdecl fgetc(FILE *Stream)
{
  int v2; // edi

  _lock_file(Stream);
  if ( --Stream->_cnt < 0 )
    v2 = _filbuf(Stream);
  else
    v2 = *(unsigned __int8 *)Stream->_ptr++;
  _unlock_file(Stream);
  return v2;
}

/* ===== _getc ===== */
/* 6201856D..62018578  11 B */
int __cdecl getc(FILE *Stream)
{
  return fgetc(Stream);
}

/* ===== sub_62018578 ===== */
/* 62018578..620186B5  317 B */
int __cdecl sub_62018578(int a1, int a2)
{
  SIZE_T v2; // esi
  int result; // eax
  LPVOID v4; // [esp+14h] [ebp-20h]
  size_t v5; // [esp+18h] [ebp-1Ch]

  v2 = a2 * a1;
  v5 = a2 * a1;
  if ( (unsigned int)(a2 * a1) <= 0xFFFFFFE0 )
  {
    if ( !v2 )
      v2 = 1;
    v2 = (v2 + 15) & 0xFFFFFFF0;
  }
  while ( 1 )
  {
    v4 = 0;
    if ( v2 <= 0xFFFFFFE0 )
    {
      if ( dword_62030C48 == 3 )
      {
        if ( v5 > dword_62030C40 )
          goto LABEL_14;
        _lock(9);
        v4 = (LPVOID)__sbh_alloc_block(v5);
        _unlock(9);
        if ( v4 )
        {
          memset(v4, 0, v5);
          goto LABEL_14;
        }
LABEL_15:
        v4 = HeapAlloc(hHeap, 8u, v2);
        goto LABEL_16;
      }
      if ( dword_62030C48 == 2 && v2 <= dword_6202F69C )
      {
        _lock(9);
        v4 = (LPVOID)sub_6201BAE4(v2 >> 4);
        _unlock(9);
        if ( !v4 )
          goto LABEL_15;
        memset(v4, 0, v2);
      }
LABEL_14:
      if ( v4 )
        return (int)v4;
      goto LABEL_15;
    }
LABEL_16:
    if ( v4 || !dword_62030850 )
      return (int)v4;
    result = _callnewh(v2);
    if ( !result )
      return result;
  }
}

/* ===== __CRT_INIT@12 ===== */
/* 620186B5..6201878E  217 B */
int __stdcall _CRT_INIT(int a1, int a2, int a3)
{
  int v3; // ecx
  int v4; // eax

  if ( a2 == 1 )
  {
    dword_62030790 = GetVersion();
    if ( !sub_6201A6AC(1) )
      return 0;
    v3 = BYTE1(dword_62030790);
    v4 = (unsigned __int8)dword_62030790;
    dword_62030790 = HIWORD(dword_62030790);
    dword_62030798 = v4;
    dword_6203079C = v3;
    dword_62030794 = v3 + (v4 << 8);
    if ( !_mtinit() )
    {
      sub_6201A709();
      return 0;
    }
    dword_62030E68 = (int)GetCommandLineA();
    dword_620307D8 = (char *)__crtGetEnvironmentStringsA();
    _ioinit();
    _setargv();
    _setenvp();
    _cinit();
    ++dword_620307D4;
  }
  else if ( a2 )
  {
    if ( a2 == 3 )
      _freeptd(0);
  }
  else
  {
    if ( dword_620307D4 <= 0 )
      return 0;
    --dword_620307D4;
    if ( !dword_620307C8 )
      _cexit();
    _ioterm();
    _mtterm();
    sub_6201A709();
  }
  return 1;
}

/* ===== DllEntryPoint ===== */
/* 6201878E..6201882B  157 B */
BOOL __stdcall DllEntryPoint(HINSTANCE hinstDLL, DWORD fdwReason, LPVOID lpReserved)
{
  bool v4; // zf
  BOOL v6; // eax
  BOOL fdwReasona; // [esp+18h] [ebp+Ch]

  if ( fdwReason )
  {
    if ( fdwReason != 1 && fdwReason != 2 )
      goto LABEL_10;
    if ( dword_62030E6C && !dword_62030E6C(hinstDLL, fdwReason, lpReserved) )
      return 0;
    v4 = _CRT_INIT((int)hinstDLL, fdwReason, (int)lpReserved) == 0;
  }
  else
  {
    v4 = dword_620307D4 == 0;
  }
  if ( v4 )
    return 0;
LABEL_10:
  v6 = DllMain(hinstDLL, fdwReason, lpReserved);
  fdwReasona = v6;
  if ( fdwReason != 1 )
  {
LABEL_13:
    if ( !fdwReason || fdwReason == 3 )
    {
      if ( !_CRT_INIT((int)hinstDLL, fdwReason, (int)lpReserved) )
        fdwReasona = 0;
      if ( fdwReasona )
      {
        if ( dword_62030E6C )
          return dword_62030E6C(hinstDLL, fdwReason, lpReserved);
      }
    }
    return fdwReasona;
  }
  if ( !v6 )
  {
    _CRT_INIT((int)hinstDLL, 0, (int)lpReserved);
    goto LABEL_13;
  }
  return fdwReasona;
}

/* ===== __amsg_exit ===== */
/* 6201882B..6201885B  48 B */
void __cdecl __noreturn _amsg_exit(DWORD NumberOfBytesWritten)
{
  if ( dword_620307E0 == 1 || !dword_620307E0 && dword_620307E4 == 1 )
    _FF_MSGBANNER();
  _NMSG_WRITE(NumberOfBytesWritten);
  off_6202D250(255);
}

/* ===== sub_6201886F ===== */
/* 6201886F..6201888B  28 B */
void *__thiscall sub_6201886F(void *this, char a2)
{
  sub_62018931(this);
  if ( (a2 & 1) != 0 )
    sub_6200DC70(this);
  return this;
}

/* ===== ??0exception@@QAE@ABQBD@Z ===== */
/* 6201888B..620188C8  61 B */
exception *__thiscall exception::exception(exception *this, const char **a2)
{
  size_t v3; // eax
  char *v4; // eax

  *(_DWORD *)this = &exception::`vftable';
  v3 = strlen(*a2);
  v4 = (char *)sub_6200DBE0(v3 + 1);
  *((_DWORD *)this + 1) = v4;
  if ( v4 )
    strcpy(v4, *a2);
  *((_DWORD *)this + 2) = 1;
  return this;
}

/* ===== ??0exception@@QAE@ABV0@@Z ===== */
/* 620188C8..62018912  74 B */
exception *__thiscall exception::exception(exception *this, const struct exception *a2)
{
  int v3; // eax
  size_t v4; // eax
  char *v5; // eax

  *(_DWORD *)this = &exception::`vftable';
  v3 = *((_DWORD *)a2 + 2);
  *((_DWORD *)this + 2) = v3;
  if ( v3 )
  {
    v4 = strlen(*((const char **)a2 + 1));
    v5 = (char *)sub_6200DBE0(v4 + 1);
    *((_DWORD *)this + 1) = v5;
    if ( v5 )
      strcpy(v5, *((const char **)a2 + 1));
  }
  else
  {
    *((_DWORD *)this + 1) = *((_DWORD *)a2 + 1);
  }
  return this;
}

/* ===== ??4exception@@QAEAAV0@ABV0@@Z ===== */
/* 62018912..62018931  31 B */
exception *__thiscall exception::operator=(exception *this, struct exception *a2)
{
  if ( this != a2 )
  {
    sub_62018931(this);
    exception::exception(this, a2);
  }
  return this;
}

/* ===== sub_62018931 ===== */
/* 62018931..62018947  22 B */
void __thiscall sub_62018931(void *this)
{
  bool v1; // zf

  v1 = *((_DWORD *)this + 2) == 0;
  *(_DWORD *)this = &exception::`vftable';
  if ( !v1 )
    sub_6200DC70(*((LPVOID *)this + 1));
}

/* ===== ?what@exception@@UBEPBDXZ ===== */
/* 62018947..62018954  13 B */
const char *__thiscall exception::what(exception *this)
{
  const char *result; // eax

  result = (const char *)*((_DWORD *)this + 1);
  if ( !result )
    return "Unknown exception";
  return result;
}

/* ===== ??1type_info@@UAE@XZ ===== */
/* 62018954..6201897D  41 B */
void __thiscall type_info::~type_info(type_info *this)
{
  void *v2; // esi

  *(_DWORD *)this = &type_info::`vftable';
  _lock(27);
  v2 = (void *)*((_DWORD *)this + 1);
  if ( v2 )
    sub_62017455(v2);
  _unlock(27);
}

/* ===== ??_Gtype_info@@UAEPAXI@Z ===== */
/* 6201897D..62018999  28 B */
type_info *__thiscall type_info::`scalar deleting destructor'(type_info *this, char a2)
{
  type_info::~type_info(this);
  if ( (a2 & 1) != 0 )
    sub_6200DC70(this);
  return this;
}

/* ===== ??8type_info@@QBEHABV0@@Z ===== */
/* 62018999..620189B4  27 B */
BOOL __thiscall type_info::operator==(const char *this, int a2)
{
  return strcmp((const char *)(a2 + 9), this + 9) == 0;
}

/* ===== ??9type_info@@QBEHABV0@@Z ===== */
/* 620189B4..620189D0  28 B */
BOOL __thiscall type_info::operator!=(const char *this, int a2)
{
  return strcmp((const char *)(a2 + 9), this + 9) != 0;
}

/* ===== ?before@type_info@@QBEHABV1@@Z ===== */
/* 620189D0..620189EF  31 B */
BOOL __thiscall type_info::before(type_info *this, const struct type_info *a2)
{
  return strcmp((const char *)a2 + 9, (const char *)this + 9) > 0;
}

/* ===== sub_620189EF ===== */
/* 620189EF..620189F3  4 B */
char *__thiscall sub_620189EF(char *this)
{
  return this + 8;
}

/* ===== sub_620189F3 ===== */
/* 620189F3..620189FE  11 B */
_DWORD *__thiscall sub_620189F3(_DWORD *this, int a2)
{
  _DWORD *result; // eax

  result = this;
  *this = &type_info::`vftable';
  return result;
}

/* ===== sub_620189FE ===== */
/* 620189FE..62018A03  5 B */
void *__thiscall sub_620189FE(void *this, int a2)
{
  return this;
}

/* ===== _strlen ===== */
/* 62018A10..62018A8B  123 B */
size_t __cdecl strlen(const char *Str)
{
  const char *v1; // ecx
  int v3; // eax
  int v4; // eax

  v1 = Str;
  if ( ((unsigned __int8)Str & 3) == 0 )
    goto main_loop;
  do
  {
    if ( !*v1++ )
      return v1 - 1 - Str;
  }
  while ( ((unsigned __int8)v1 & 3) != 0 );
  while ( 1 )
  {
    do
    {
main_loop:
      v3 = (*(_DWORD *)v1 + 2130640639) ^ ~*(_DWORD *)v1;
      v1 += 4;
    }
    while ( (v3 & 0x81010100) == 0 );
    v4 = *((_DWORD *)v1 - 1);
    if ( !(_BYTE)v4 )
      break;
    if ( !BYTE1(v4) )
      return v1 - 3 - Str;
    if ( (v4 & 0xFF0000) == 0 )
      return v1 - 2 - Str;
    if ( (v4 & 0xFF000000) == 0 )
      return v1 - 1 - Str;
  }
  return v1 - 4 - Str;
}

/* ===== __EH_prolog ===== */
/* 62018A8C..62018AAB  31 B */
void _EH_prolog()
{
  __asm { retn; Return Near from Procedure }
}

/* ===== __CxxThrowException@8 ===== */
/* 62018AAB..62018AE5  58 B */
void __stdcall __noreturn _CxxThrowException(void *pExceptionObject, _ThrowInfo *pThrowInfo)
{
  DWORD dwExceptionCode[8]; // [esp+8h] [ebp-20h] BYREF

  qmemcpy(dwExceptionCode, dword_620275B0, sizeof(dwExceptionCode));
  dwExceptionCode[6] = (DWORD)pExceptionObject;
  dwExceptionCode[7] = (DWORD)pThrowInfo;
  RaiseException(dwExceptionCode[0], dwExceptionCode[1], dwExceptionCode[4], &dwExceptionCode[5]);
}

/* ===== _memcpy_0 ===== */
/* 62018AF0..62018E25  821 B */
void *__cdecl memcpy_0(void *a1, const void *Src, size_t Size)
{
  char *v3; // esi
  char *v4; // edi
  size_t v5; // ecx
  void *result; // eax
  char *v7; // esi
  char *v8; // edi
  size_t v9; // ecx

  v3 = (char *)Src;
  v4 = (char *)a1;
  if ( a1 > Src && a1 < (char *)Src + Size )
  {
    v7 = (char *)Src + Size - 4;
    v8 = (char *)a1 + Size - 4;
    if ( ((unsigned __int8)v8 & 3) == 0 )
    {
      v9 = Size >> 2;
      if ( Size >> 2 >= 8 )
      {
        while ( v9 )
        {
          *(_DWORD *)v8 = *(_DWORD *)v7;
          v7 -= 4;
          v8 -= 4;
          --v9;
        }
        switch ( Size & 3 )
        {
          case 0u:
            goto TrailDown0_0;
          case 1u:
            goto TrailDown1_0;
          case 2u:
            goto TrailDown2_0;
          case 3u:
            goto TrailDown3_0;
        }
      }
      switch ( Size & 3 )
      {
        case 0u:
          goto TrailDown0_0;
        case 1u:
          goto TrailDown1_0;
        case 2u:
          goto TrailDown2_0;
        case 3u:
          goto TrailDown3_0;
      }
    }
    switch ( Size )
    {
      case 0u:
TrailDown0_0:
        result = a1;
        break;
      case 1u:
TrailDown1_0:
        v8[3] = v7[3];
        result = a1;
        break;
      case 2u:
TrailDown2_0:
        v8[3] = v7[3];
        v8[2] = v7[2];
        result = a1;
        break;
      case 3u:
TrailDown3_0:
        v8[3] = v7[3];
        v8[2] = v7[2];
        v8[1] = v7[1];
        result = a1;
        break;
      default:
        __asm { jmp     dword ptr ds:(loc_62018CD4+4)[eax*4]; Indirect Near Jump }
        return result;
    }
  }
  else
  {
    if ( ((unsigned __int8)a1 & 3) != 0 )
    {
      if ( Size >= 4 )
        __asm { jmp     dword ptr ds:(loc_62018B4C+4)[eax*4]; Indirect Near Jump }
      __asm { jmp     dword ptr ds:TrailUp0_0[ecx*4]; jumptable 62018B25 case 0 }
    }
    v5 = Size >> 2;
    switch ( v5 )
    {
      case 0u:
        goto UnwindUp0_0;
      case 1u:
        goto UnwindUp1_0;
      case 2u:
        goto UnwindUp2_0;
      case 3u:
        goto UnwindUp3_0;
      case 4u:
        goto UnwindUp4_0;
      case 5u:
        goto UnwindUp5_0;
      case 6u:
        goto UnwindUp6_0;
      case 7u:
        *((_DWORD *)a1 + v5 - 7) = *((_DWORD *)Src + v5 - 7);
UnwindUp6_0:
        *((_DWORD *)a1 + v5 - 6) = *((_DWORD *)Src + v5 - 6);
UnwindUp5_0:
        *((_DWORD *)a1 + v5 - 5) = *((_DWORD *)Src + v5 - 5);
UnwindUp4_0:
        *((_DWORD *)a1 + v5 - 4) = *((_DWORD *)Src + v5 - 4);
UnwindUp3_0:
        *((_DWORD *)a1 + v5 - 3) = *((_DWORD *)Src + v5 - 3);
UnwindUp2_0:
        *((_DWORD *)a1 + v5 - 2) = *((_DWORD *)Src + v5 - 2);
UnwindUp1_0:
        *((_DWORD *)a1 + v5 - 1) = *((_DWORD *)Src + v5 - 1);
        v3 = (char *)Src + 4 * v5;
        v4 = (char *)a1 + 4 * v5;
UnwindUp0_0:
        switch ( Size & 3 )
        {
          case 0u:
            goto TrailUp0_0;
          case 1u:
            goto TrailUp1_0;
          case 2u:
            goto TrailUp2_0;
          case 3u:
            goto TrailUp3_0;
        }
      default:
        qmemcpy(a1, Src, 4 * v5);
        v3 = (char *)Src + 4 * v5;
        v4 = (char *)a1 + 4 * v5;
        switch ( Size & 3 )
        {
          case 0u:
TrailUp0_0:
            result = a1;
            break;
          case 1u:
TrailUp1_0:
            *v4 = *v3;
            result = a1;
            break;
          case 2u:
TrailUp2_0:
            *v4 = *v3;
            v4[1] = v3[1];
            result = a1;
            break;
          case 3u:
TrailUp3_0:
            *v4 = *v3;
            v4[1] = v3[1];
            v4[2] = v3[2];
            result = a1;
            break;
        }
        break;
    }
  }
  return result;
}

/* ===== __except_handler3 ===== */
/* 62018E30..62018EED  189 B */
int __cdecl _except_handler3(int a1, _DWORD *TargetFrame, int a3)
{
  int *v3; // ebp
  _DWORD *v4; // ebx
  int v5; // esi
  int v6; // edi
  int v7; // eax
  int v8; // edi
  int v9; // ecx
  _DWORD v11[2]; // [esp+10h] [ebp-8h] BYREF
  int savedregs; // [esp+18h] [ebp+0h] BYREF

  v3 = &savedregs;
  v4 = TargetFrame;
  if ( (*(_DWORD *)(a1 + 4) & 6) != 0 )
  {
    _local_unwind2((int)TargetFrame, -1);
    return 1;
  }
  else
  {
    v11[0] = a1;
    v11[1] = a3;
    *(TargetFrame - 1) = v11;
    v5 = TargetFrame[3];
    v6 = TargetFrame[2];
    while ( v5 != -1 )
    {
      if ( *(_DWORD *)(v6 + 12 * v5 + 4) )
      {
        v7 = (*(int (**)(void))(v6 + 12 * v5 + 4))();
        v4 = (_DWORD *)v3[3];
        if ( v7 )
        {
          if ( v7 < 0 )
            return 0;
          v8 = v4[2];
          _global_unwind2((PVOID)v3[3]);
          v3 = v4 + 4;
          _local_unwind2((int)v4, v5);
          _NLG_Notify(*(_DWORD *)(v8 + 12 * v5 + 8), (int)(v4 + 4), 1);
          v4[3] = *(_DWORD *)(v8 + 4 * v9);
          (*(void (**)(void))(v8 + 4 * v9 + 8))();
        }
      }
      v6 = v4[2];
      v5 = *(_DWORD *)(v6 + 12 * v5);
    }
    return 1;
  }
}

/* ===== __seh_longjmp_unwind@4 ===== */
/* 62018EED..62018F08  27 B */
int __stdcall _seh_longjmp_unwind(int a1)
{
  return _local_unwind2(*(_DWORD *)(a1 + 24), *(_DWORD *)(a1 + 28));
}

/* ===== ?terminate@@YAXXZ ===== */
/* 62018F08..62018F69  97 B */
void __cdecl __noreturn terminate()
{
  int v0; // eax

  if ( *(_DWORD *)(_getptd() + 96) )
  {
    v0 = _getptd();
    (*(void (**)(void))(v0 + 96))();
  }
  abort();
}

/* ===== ?unexpected@@YAXXZ ===== */
/* 62018F69..62018F81  24 B */
void __cdecl __noreturn unexpected()
{
  int v0; // eax

  if ( *(_DWORD *)(_getptd() + 100) )
  {
    v0 = _getptd();
    (*(void (**)(void))(v0 + 100))();
  }
  terminate();
}

/* ===== sub_62018F81 ===== */
/* 62018F81..62018FD7  86 B */
void __thiscall __noreturn sub_62018F81(EXCEPTION_POINTERS *this)
{
  int v1; // [esp-Ch] [ebp-24h] BYREF
  CPPEH_RECORD ms_exc; // [esp+0h] [ebp-18h]

  ms_exc.registration.ScopeTable = stru_620275E8;
  ms_exc.registration.ExceptionHandler = _except_handler3;
  ms_exc.registration.Next = (struct _EH3_EXCEPTION_REGISTRATION *)NtCurrentTeb()->NtTib.ExceptionList;
  ms_exc.exc_ptr = this;
  ms_exc.old_esp = (DWORD)&v1;
  ms_exc.registration.TryLevel = 0;
  if ( off_6202D280 )
  {
    ms_exc.registration.TryLevel = 1;
    off_6202D280();
  }
  ms_exc.registration.TryLevel = -1;
  terminate();
}

/* ===== ___InternalCxxFrameHandler ===== */
/* 62018FD7..62019072  155 B */
int __cdecl __InternalCxxFrameHandler(
        struct EHExceptionRecord *a1,
        struct EHRegistrationNode *a2,
        struct _CONTEXT *a3,
        void *a4,
        struct _s_FuncInfo *a5,
        int a6,
        struct EHRegistrationNode *a7,
        unsigned __int8 a8)
{
  EXCEPTION_POINTERS *v8; // ecx
  int (__cdecl *pForwardCompat)(); // ecx

  if ( *(_DWORD *)a5 != 429065504 )
    sub_62018F81(v8);
  if ( (a1->ExceptionFlags & 0x66) != 0 )
  {
    if ( a5->maxState )
    {
      if ( !a6 )
        __FrameUnwindToState(a2, a4, a5, -1);
    }
  }
  else if ( a5->nTryBlocks )
  {
    if ( a1->ExceptionCode == -529697949 && a1->params.magicNumber > 0x19930520 )
    {
      pForwardCompat = a1->params.pThrowInfo->pForwardCompat;
      if ( pForwardCompat )
        return ((int (__cdecl *)(struct EHExceptionRecord *, struct EHRegistrationNode *, struct _CONTEXT *, void *, struct _s_FuncInfo *, int, struct EHRegistrationNode *, _DWORD))pForwardCompat)(
                 a1,
                 a2,
                 a3,
                 a4,
                 a5,
                 a6,
                 a7,
                 a8);
    }
    FindHandler(a1, a2, a3, a4, a5, a8, a6, a7);
  }
  return 1;
}

/* ===== ?FindHandler@@YAXPAUEHExceptionRecord@@PAUEHRegistrationNode@@PAU_CONTEXT@@PAXPBU_s_FuncInfo@@EH1@Z ===== */
/* 62019072..62019225  435 B */
void __cdecl FindHandler(
        struct EHExceptionRecord *ExceptionRecord,
        struct EHRegistrationNode *a2,
        struct _CONTEXT *a3,
        void *a4,
        EXCEPTION_POINTERS *a5,
        char a6,
        int a7,
        struct EHRegistrationNode *TargetFrame)
{
  EXCEPTION_POINTERS *v8; // ecx
  struct EHExceptionRecord *v9; // esi
  int v10; // edi
  const struct _s_TryBlockMapEntry *v11; // ebx
  CatchableTypeArray *pCatchableTypeArray; // eax
  const struct _s_CatchableType **arrayOfCatchableTypes; // edi
  EXCEPTION_POINTERS *v14; // [esp-10h] [ebp-28h]
  unsigned int v15; // [esp+0h] [ebp-18h] BYREF
  unsigned __int8 v16[4]; // [esp+4h] [ebp-14h]
  int state; // [esp+8h] [ebp-10h]
  int nCatches; // [esp+Ch] [ebp-Ch]
  int nCatchableTypes; // [esp+10h] [ebp-8h]
  unsigned int v20; // [esp+14h] [ebp-4h] BYREF
  const struct _s_HandlerType *ExceptionRecorda; // [esp+20h] [ebp+8h]

  v16[0] = 0;
  state = a2->state;
  if ( state < -1 || (v8 = a5, state >= (int)a5->ContextRecord) )
    sub_62018F81(v8);
  v9 = ExceptionRecord;
  if ( ExceptionRecord->ExceptionCode != -529697949 )
    goto LABEL_35;
  if ( ExceptionRecord->NumberParameters == 3
    && ExceptionRecord->params.magicNumber == 429065504
    && !ExceptionRecord->params.pThrowInfo )
  {
    if ( !*(_DWORD *)(_getptd() + 108) )
      return;
    v9 = *(struct EHExceptionRecord **)(_getptd() + 108);
    a3 = *(struct _CONTEXT **)(_getptd() + 112);
    v16[0] = 1;
    if ( !_ValidateRead(v9, 1u) )
      sub_62018F81(v14);
    if ( v9->ExceptionCode != -529697949 )
      goto LABEL_35;
    if ( v9->NumberParameters == 3 && v9->params.magicNumber == 429065504 && !v9->params.pThrowInfo )
      sub_62018F81(v14);
  }
  if ( v9->ExceptionCode != -529697949 || v9->NumberParameters != 3 || v9->params.magicNumber != 429065504 )
  {
LABEL_35:
    if ( a6 )
      terminate();
    FindHandlerForForeignException(v9, a2, a3, a4, (const struct _s_FuncInfo *)a5, state, a7, TargetFrame);
    return;
  }
  v10 = state;
  v11 = (const struct _s_TryBlockMapEntry *)_GetRangeOfTrysToCheck(
                                              (const struct _s_FuncInfo *)a5,
                                              a7,
                                              state,
                                              &v20,
                                              &v15);
  while ( v20 < v15 )
  {
    if ( v11->tryLow <= v10 && v10 <= v11->tryHigh )
    {
      ExceptionRecorda = (const struct _s_HandlerType *)v11->pHandlerArray;
      nCatches = v11->nCatches;
      if ( nCatches > 0 )
      {
        while ( 1 )
        {
          pCatchableTypeArray = v9->params.pThrowInfo->pCatchableTypeArray;
          arrayOfCatchableTypes = (const struct _s_CatchableType **)pCatchableTypeArray->arrayOfCatchableTypes;
          nCatchableTypes = pCatchableTypeArray->nCatchableTypes;
          if ( nCatchableTypes > 0 )
            break;
LABEL_27:
          --nCatches;
          ++ExceptionRecorda;
          if ( nCatches <= 0 )
            goto LABEL_30;
        }
        while ( !TypeMatch(ExceptionRecorda, *arrayOfCatchableTypes, v9->params.pThrowInfo) )
        {
          --nCatchableTypes;
          ++arrayOfCatchableTypes;
          if ( nCatchableTypes <= 0 )
            goto LABEL_27;
        }
        CatchIt(
          (PEXCEPTION_RECORD)v9,
          a2,
          a3,
          a4,
          (const struct _s_FuncInfo *)a5,
          ExceptionRecorda,
          *arrayOfCatchableTypes,
          v11,
          a7,
          TargetFrame,
          v16[0]);
      }
LABEL_30:
      v10 = state;
    }
    ++v20;
    ++v11;
  }
  if ( a6 )
    unknown_libname_9(v9, 1);
}

/* ===== ?FindHandlerForForeignException@@YAXPAUEHExceptionRecord@@PAUEHRegistrationNode@@PAU_CONTEXT@@PAXPBU_s_FuncInfo@@HH1@Z ===== */
/* 62019225..620192CF  170 B */
void __cdecl FindHandlerForForeignException(
        EXCEPTION_RECORD *ExceptionRecord,
        struct EHRegistrationNode *a2,
        struct _CONTEXT *a3,
        void *a4,
        const struct _s_FuncInfo *a5,
        __ehstate_t a6,
        int a7,
        struct EHRegistrationNode *TargetFrame)
{
  const struct _s_TryBlockMapEntry *v8; // esi
  int v9; // eax
  int v10; // ecx
  unsigned int v11; // [esp+8h] [ebp-8h] BYREF
  unsigned int v12; // [esp+Ch] [ebp-4h] BYREF

  if ( !*(_DWORD *)(_getptd() + 104)
    || !_CallSETranslator((struct EHExceptionRecord *)ExceptionRecord, a2, a3, a4, a5, a7, TargetFrame) )
  {
    v8 = (const struct _s_TryBlockMapEntry *)_GetRangeOfTrysToCheck(a5, a7, a6, &v12, &v11);
    while ( v12 < v11 )
    {
      if ( a6 >= v8->tryLow && a6 <= v8->tryHigh )
      {
        v9 = (int)&v8->pHandlerArray[v8->nCatches];
        v10 = *(_DWORD *)(v9 - 12);
        if ( !v10 || !*(_BYTE *)(v10 + 8) )
          CatchIt(ExceptionRecord, a2, a3, a4, a5, (const struct _s_HandlerType *)(v9 - 16), 0, v8, a7, TargetFrame, 1u);
      }
      ++v12;
      ++v8;
    }
  }
}

/* ===== ?TypeMatch@@YAHPBU_s_HandlerType@@PBU_s_CatchableType@@PBU_s_ThrowInfo@@@Z ===== */
/* 620192CF..6201932C  93 B */
BOOL __cdecl TypeMatch(
        const struct _s_HandlerType *a1,
        const struct _s_CatchableType *a2,
        const struct _s_ThrowInfo *a3)
{
  TypeDescriptor *pType; // eax
  TypeDescriptor *v4; // ecx
  BOOL result; // eax

  pType = a1->pType;
  result = 1;
  if ( pType && pType->name[0] )
  {
    v4 = a2->pType;
    if ( pType != v4 )
    {
      if ( strcmp(pType->name, v4->name) )
        return 0;
    }
    if ( (a2->properties & 2) != 0 && (a1->adjectives & 8) == 0
      || (a3->attributes & 1) != 0 && (a1->adjectives & 1) == 0
      || (a3->attributes & 2) != 0 && (a1->adjectives & 2) == 0 )
    {
      return 0;
    }
  }
  return result;
}

/* ===== ___FrameUnwindToState ===== */
/* 6201932C..620193CA  158 B */
void __cdecl __FrameUnwindToState(int a1, int a2, int a3, int a4)
{
  EXCEPTION_POINTERS *v4; // ecx
  int i; // esi
  int v6; // eax

  for ( i = *(_DWORD *)(a1 + 8); i != a4; i = *(_DWORD *)(*(_DWORD *)(a3 + 8) + 8 * i) )
  {
    if ( i <= -1 || i >= *(_DWORD *)(a3 + 4) )
      sub_62018F81(v4);
    v6 = *(_DWORD *)(*(_DWORD *)(a3 + 8) + 8 * i + 4);
    if ( v6 )
      _CallSettingFrame(v6, a1, 259);
  }
  *(_DWORD *)(a1 + 8) = i;
}

/* ===== unknown_libname_8 ===== */
/* 620193CA..620193E0  22 B */
// Microsoft VisualC 2-14/net runtime
int __cdecl unknown_libname_8(_DWORD **a1)
{
  if ( **a1 == -529697949 )
    terminate();
  return 0;
}

/* ===== ?CatchIt@@YAXPAUEHExceptionRecord@@PAUEHRegistrationNode@@PAU_CONTEXT@@PAXPBU_s_FuncInfo@@PBU_s_HandlerType@@PBU_s_CatchableType@@PBU_s_TryBlockMapEntry@@H1E@Z ===== */
/* 620193E0..6201945B  123 B */
void __cdecl CatchIt(
        struct EHExceptionRecord *ExceptionRecord,
        struct EHRegistrationNode *a2,
        struct _CONTEXT *a3,
        void *a4,
        const struct _s_FuncInfo *a5,
        struct _s_HandlerType *a6,
        const struct _s_CatchableType *a7,
        const struct _s_TryBlockMapEntry *a8,
        int a9,
        PVOID TargetFrame)
{
  void (__stdcall *v10)(void *, struct EHRegistrationNode *); // eax

  if ( a7 )
    BuildCatchObject(ExceptionRecord, a2, a6, a7);
  if ( TargetFrame )
    _UnwindNestedFrames((struct _EXCEPTION_REGISTRATION_RECORD **)a6, TargetFrame, (PEXCEPTION_RECORD)ExceptionRecord);
  else
    _UnwindNestedFrames((struct _EXCEPTION_REGISTRATION_RECORD **)a6, a2, (PEXCEPTION_RECORD)ExceptionRecord);
  __FrameUnwindToState((int)a2, (int)a4, (int)a5, a8->tryLow);
  a2->state = a8->tryHigh + 1;
  v10 = (void (__stdcall *)(void *, struct EHRegistrationNode *))CallCatchBlock(
                                                                   ExceptionRecord,
                                                                   a2,
                                                                   a3,
                                                                   a5,
                                                                   a6->addressOfHandler,
                                                                   a9,
                                                                   0x100u);
  if ( v10 )
    _JumpToContinuation(v10, a2);
}

/* ===== ?CallCatchBlock@@YAPAXPAUEHExceptionRecord@@PAUEHRegistrationNode@@PAU_CONTEXT@@PBU_s_FuncInfo@@PAXHK@Z ===== */
/* 6201945B..62019576  283 B */
void *__cdecl CallCatchBlock(
        struct EHExceptionRecord *a1,
        struct EHRegistrationNode *a2,
        struct _CONTEXT *a3,
        const struct _s_FuncInfo *a4,
        void *a5,
        int a6,
        unsigned int a7)
{
  char v8; // al
  void *v9; // [esp+Ch] [ebp-2Ch]
  __ehstate_t state; // [esp+10h] [ebp-28h]
  int v11; // [esp+18h] [ebp-20h]
  int v12; // [esp+1Ch] [ebp-1Ch]

  state = a2[-1].state;
  v12 = *(_DWORD *)(_getptd() + 108);
  v11 = *(_DWORD *)(_getptd() + 112);
  *(_DWORD *)(_getptd() + 108) = a1;
  *(_DWORD *)(_getptd() + 112) = a3;
  v9 = _CallCatchBlock2(a2, a4, a5, a6, a7);
  a2[-1].state = state;
  *(_DWORD *)(_getptd() + 108) = v12;
  *(_DWORD *)(_getptd() + 112) = v11;
  if ( a1->ExceptionCode == -529697949 && a1->NumberParameters == 3 && a1->params.magicNumber == 429065504 && v9 )
  {
    v8 = _abnormal_termination();
    unknown_libname_9(a1, v8);
  }
  return v9;
}

/* ===== ?ExFilterRethrow@@YAHPAU_EXCEPTION_POINTERS@@@Z ===== */
/* 62019576..620195A0  42 B */
BOOL __cdecl ExFilterRethrow(struct _EXCEPTION_POINTERS *a1)
{
  PEXCEPTION_RECORD ExceptionRecord; // eax

  ExceptionRecord = a1->ExceptionRecord;
  return a1->ExceptionRecord->ExceptionCode == -529697949
      && ExceptionRecord->NumberParameters == 3
      && ExceptionRecord->ExceptionInformation[0] == 429065504
      && !ExceptionRecord->ExceptionInformation[2];
}

/* ===== ?BuildCatchObject@@YAXPAUEHExceptionRecord@@PAUEHRegistrationNode@@PBU_s_HandlerType@@PBU_s_CatchableType@@@Z ===== */
/* 620195A0..62019764  452 B */
void __cdecl BuildCatchObject(
        struct EHExceptionRecord *a1,
        struct EHRegistrationNode *a2,
        const struct _s_HandlerType *a3,
        const struct _s_CatchableType *a4)
{
  TypeDescriptor *pType; // eax
  ptrdiff_t dispCatchObj; // eax
  void **v6; // edi
  int v7; // eax
  EXCEPTION_POINTERS *v8; // ecx
  int v9; // eax
  void *pExceptionObject; // eax
  void *v11; // eax
  int v12; // eax
  int v13; // eax
  int v14; // eax
  int v15; // eax
  const void *v16; // eax
  int v17; // eax
  int v18; // eax
  int v19; // eax
  void *v20; // [esp-8h] [ebp-30h]
  EXCEPTION_POINTERS *v21; // [esp-4h] [ebp-2Ch]
  EXCEPTION_POINTERS *v22; // [esp-4h] [ebp-2Ch]
  EXCEPTION_POINTERS *v23; // [esp-4h] [ebp-2Ch]
  EXCEPTION_POINTERS *v24; // [esp-4h] [ebp-2Ch]
  EXCEPTION_POINTERS *v25; // [esp-4h] [ebp-2Ch]
  EXCEPTION_POINTERS *v26; // [esp-4h] [ebp-2Ch]
  size_t sizeOrOffset; // [esp-4h] [ebp-2Ch]
  EXCEPTION_POINTERS *v28; // [esp-4h] [ebp-2Ch]
  EXCEPTION_POINTERS *v29; // [esp-4h] [ebp-2Ch]
  EXCEPTION_POINTERS *v30; // [esp-4h] [ebp-2Ch]

  pType = a3->pType;
  if ( pType )
  {
    if ( pType->name[0] )
    {
      dispCatchObj = a3->dispCatchObj;
      if ( dispCatchObj )
      {
        v6 = (void **)((char *)&a2[1].pNext + dispCatchObj);
        if ( (a3->adjectives & 8) != 0 )
        {
          v7 = _ValidateRead(a1->params.pExceptionObject, 1u);
          v8 = v21;
          if ( v7 )
          {
            v9 = _ValidateWrite(v6, 1u);
            v8 = v22;
            if ( v9 )
            {
              pExceptionObject = a1->params.pExceptionObject;
              *v6 = pExceptionObject;
              v11 = AdjustPointer(pExceptionObject, &a4->thisDisplacement);
LABEL_8:
              *v6 = v11;
              return;
            }
          }
LABEL_25:
          sub_62018F81(v8);
        }
        if ( (a4->properties & 1) != 0 )
        {
          v12 = _ValidateRead(a1->params.pExceptionObject, 1u);
          v8 = v23;
          if ( !v12 )
            goto LABEL_25;
          v13 = _ValidateWrite(v6, 1u);
          v8 = v24;
          if ( !v13 )
            goto LABEL_25;
          memcpy(v6, a1->params.pExceptionObject, a4->sizeOrOffset);
          if ( a4->sizeOrOffset == 4 && *v6 )
          {
            v11 = AdjustPointer(*v6, &a4->thisDisplacement);
            goto LABEL_8;
          }
        }
        else
        {
          v20 = a1->params.pExceptionObject;
          if ( a4->copyFunction )
          {
            v17 = _ValidateRead(v20, 1u);
            v8 = v28;
            if ( !v17 )
              goto LABEL_25;
            v18 = _ValidateWrite(v6, 1u);
            v8 = v29;
            if ( !v18 )
              goto LABEL_25;
            v19 = _ValidateExecute((FARPROC)a4->copyFunction);
            v8 = v30;
            if ( !v19 )
              goto LABEL_25;
            if ( (a4->properties & 4) != 0 )
            {
              AdjustPointer(a1->params.pExceptionObject, &a4->thisDisplacement);
              sub_6201682A((int)v6, (int)a4->copyFunction);
            }
            else
            {
              AdjustPointer(a1->params.pExceptionObject, &a4->thisDisplacement);
              sub_62016823((int)v6, (int)a4->copyFunction);
            }
          }
          else
          {
            v14 = _ValidateRead(v20, 1u);
            v8 = v25;
            if ( !v14 )
              goto LABEL_25;
            v15 = _ValidateWrite(v6, 1u);
            v8 = v26;
            if ( !v15 )
              goto LABEL_25;
            sizeOrOffset = a4->sizeOrOffset;
            v16 = AdjustPointer(a1->params.pExceptionObject, &a4->thisDisplacement);
            memcpy(v6, v16, sizeOrOffset);
          }
        }
      }
    }
  }
}

/* ===== unknown_libname_9 ===== */
/* 62019764..620197CB  103 B */
// Microsoft VisualC 2-14/net runtime
int __cdecl unknown_libname_9(int a1)
{
  int result; // eax
  int v2; // ecx

  result = a1;
  if ( a1 )
  {
    v2 = *(_DWORD *)(*(_DWORD *)(a1 + 28) + 4);
    if ( v2 )
      return sub_6201681C(*(_DWORD *)(a1 + 24), v2);
  }
  return result;
}

/* ===== ?AdjustPointer@@YAPAXPAXABUPMD@@@Z ===== */
/* 620197CB..620197EE  35 B */
char *__cdecl AdjustPointer(char *a1, const struct PMD *a2)
{
  int pdisp; // edx
  char *result; // eax

  pdisp = a2->pdisp;
  result = &a1[a2->mdisp];
  if ( pdisp >= 0 )
    result += pdisp + *(_DWORD *)(*(_DWORD *)&a1[pdisp] + a2->vdisp);
  return result;
}

/* ===== __CallSettingFrame@12 ===== */
/* 620197F0..6201983C  76 B */
void __stdcall _CallSettingFrame(int a1, int a2, int a3)
{
  void (*v3)(void); // eax
  int v4; // ecx

  _NLG_Notify1(a3);
  v3();
  v4 = a3;
  if ( a3 == 256 )
    v4 = 2;
  _NLG_Notify1(v4);
}

/* ===== __mtinit ===== */
/* 6201983C..62019890  84 B */
int _mtinit()
{
  DWORD *v0; // eax
  DWORD *v1; // esi
  DWORD CurrentThreadId; // eax

  _mtinitlocks();
  dwTlsIndex = TlsAlloc();
  if ( dwTlsIndex == -1 )
    return 0;
  v0 = (DWORD *)sub_62018578(1, 116);
  v1 = v0;
  if ( !v0 || !TlsSetValue(dwTlsIndex, v0) )
    return 0;
  _initptd(v1);
  CurrentThreadId = GetCurrentThreadId();
  v1[1] = -1;
  *v1 = CurrentThreadId;
  return 1;
}

/* ===== __mtterm ===== */
/* 62019890..620198AE  30 B */
DWORD _mtterm()
{
  DWORD result; // eax

  _mtdeletelocks();
  result = dwTlsIndex;
  if ( dwTlsIndex != -1 )
  {
    result = TlsFree(dwTlsIndex);
    dwTlsIndex = -1;
  }
  return result;
}

/* ===== __initptd ===== */
/* 620198AE..620198C1  19 B */
int __cdecl _initptd(int a1)
{
  int result; // eax

  result = a1;
  *(_DWORD *)(a1 + 80) = dword_6202F6A0;
  *(_DWORD *)(a1 + 20) = 1;
  return result;
}

/* ===== __getptd ===== */
/* 620198C1..62019928  103 B */
_DWORD *__cdecl _getptd()
{
  DWORD LastError; // edi
  _DWORD *Value; // esi
  _DWORD *v2; // eax
  DWORD CurrentThreadId; // eax

  LastError = GetLastError();
  Value = TlsGetValue(dwTlsIndex);
  if ( !Value )
  {
    v2 = (_DWORD *)sub_62018578(1, 116);
    Value = v2;
    if ( !v2 || !TlsSetValue(dwTlsIndex, v2) )
      _amsg_exit(0x10u);
    _initptd((int)Value);
    CurrentThreadId = GetCurrentThreadId();
    Value[1] = -1;
    *Value = CurrentThreadId;
  }
  SetLastError(LastError);
  return Value;
}

/* ===== __freeptd ===== */
/* 62019928..620199C8  160 B */
DWORD __cdecl _freeptd(LPVOID *lpMem)
{
  DWORD result; // eax
  LPVOID *Value; // esi

  result = dwTlsIndex;
  if ( dwTlsIndex != -1 )
  {
    Value = lpMem;
    if ( lpMem || (Value = (LPVOID *)TlsGetValue(dwTlsIndex)) != 0 )
    {
      if ( Value[9] )
        sub_62017455(Value[9]);
      if ( Value[10] )
        sub_62017455(Value[10]);
      if ( Value[12] )
        sub_62017455(Value[12]);
      if ( Value[14] )
        sub_62017455(Value[14]);
      if ( Value[16] )
        sub_62017455(Value[16]);
      if ( Value[17] )
        sub_62017455(Value[17]);
      if ( Value[20] != dword_6202F6A0 )
        sub_62017455(Value[20]);
      sub_62017455(Value);
    }
    return TlsSetValue(dwTlsIndex, 0);
  }
  return result;
}

/* ===== GetCurrentThreadId ===== */
/* 620199C8..620199CE  6 B */
// attributes: thunk
DWORD __stdcall GetCurrentThreadId()
{
  return __imp_GetCurrentThreadId();
}

/* ===== GetCurrentThread ===== */
/* 620199CE..620199D4  6 B */
// attributes: thunk
HANDLE __stdcall GetCurrentThread()
{
  return __imp_GetCurrentThread();
}

/* ===== __isctype ===== */
/* 620199D4..62019A49  117 B */
int __cdecl _isctype(int C, int Type)
{
  int v2; // ecx
  int v3; // eax
  int result; // eax
  int SrcStr; // [esp+0h] [ebp-4h] BYREF

  SrcStr = v2;
  if ( (unsigned int)(C + 1) <= 0x100 )
  {
    v3 = *((unsigned __int16 *)off_6202D294 + C);
    return Type & v3;
  }
  if ( *((char *)off_6202D294 + 2 * BYTE1(C) + 1) >= 0 )
  {
    LOWORD(SrcStr) = (unsigned __int8)C;
    result = __crtGetStringTypeA(1u, (LPCSTR)&SrcStr, 1, (LPWORD)&C + 1, 0, 0, 1);
  }
  else
  {
    LOBYTE(SrcStr) = BYTE1(C);
    *(_WORD *)((char *)&SrcStr + 1) = (unsigned __int8)C;
    result = __crtGetStringTypeA(1u, (LPCSTR)&SrcStr, 2, (LPWORD)&C + 1, 0, 0, 1);
  }
  if ( result )
  {
    v3 = HIWORD(C);
    return Type & v3;
  }
  return result;
}

/* ===== __allmul ===== */
/* 62019A50..62019A84  52 B */
unsigned __int64 __stdcall _allmul(__int64 a1, __int64 a2)
{
  if ( HIDWORD(a1) | HIDWORD(a2) )
    return a1 * a2;
  else
    return (unsigned int)a2 * (unsigned __int64)(unsigned int)a1;
}

/* ===== __toupper ===== */
/* 62019A84..62019A8C  8 B */
int __cdecl _toupper(int C)
{
  return C - 32;
}

/* ===== _toupper ===== */
/* 62019A8C..62019AFB  111 B */
int __cdecl toupper(int C)
{
  int v1; // ebx
  int result; // eax
  int Ca; // [esp+8h] [ebp+4h]

  v1 = 0;
  if ( dword_6203098C )
  {
    InterlockedIncrement(&dword_62030B18);
    if ( dword_62030B14 )
    {
      InterlockedDecrement(&dword_62030B18);
      _lock(19);
      v1 = 1;
    }
    Ca = toupper_0(C);
    if ( v1 )
      _unlock(19);
    else
      InterlockedDecrement(&dword_62030B18);
    return Ca;
  }
  else
  {
    result = C;
    if ( C >= 97 && C <= 122 )
      return C - 32;
  }
  return result;
}

/* ===== _toupper_0 ===== */
/* 62019AFB..62019BC7  204 B */
int __cdecl toupper_0(int C)
{
  int result; // eax
  int v2; // ebx
  int v3; // eax
  int v4; // eax
  CHAR DestStr[4]; // [esp+4h] [ebp-4h] BYREF

  if ( dword_6203098C )
  {
    v2 = C;
    if ( (C >= 256 || (cbMultiByte <= 1 ? (v3 = *((_BYTE *)off_6202D294 + 2 * C) & 2) : (v3 = _isctype(C, 2)), v3))
      && (*((char *)off_6202D294 + 2 * BYTE1(v2) + 1) >= 0
        ? (LOWORD(C) = (unsigned __int8)v2,
           v4 = __crtLCMapStringA(dword_6203098C, 0x200u, (LPCSTR)&C, 1, DestStr, 3, 0, 1))
        : (LOBYTE(C) = BYTE1(v2),
           *(_WORD *)((char *)&C + 1) = (unsigned __int8)v2,
           v4 = __crtLCMapStringA(dword_6203098C, 0x200u, (LPCSTR)&C, 2, DestStr, 3, 0, 1)),
          v4) )
    {
      if ( v4 == 1 )
        return (unsigned __int8)DestStr[0];
      else
        return *(unsigned __int16 *)DestStr;
    }
    else
    {
      return v2;
    }
  }
  else
  {
    result = C;
    if ( C >= 97 && C <= 122 )
      return C - 32;
  }
  return result;
}

/* ===== sub_62019BC7 ===== */
/* 62019BC7..62019EF6  815 B */
void *__cdecl sub_62019BC7(LPVOID lpMem, SIZE_T dwBytes)
{
  void *v2; // ebx
  void *result; // eax
  SIZE_T v4; // esi
  int block; // eax
  size_t v6; // eax
  size_t v7; // eax
  unsigned __int8 *v8; // eax
  unsigned __int8 *v9; // edi
  size_t v10; // eax
  size_t v11; // eax
  int v12; // [esp+Ch] [ebp-38h] BYREF
  size_t v13; // [esp+10h] [ebp-34h]
  unsigned __int8 *v14; // [esp+14h] [ebp-30h]
  int v15; // [esp+18h] [ebp-2Ch] BYREF
  int v16; // [esp+1Ch] [ebp-28h]
  void *v17; // [esp+20h] [ebp-24h]
  size_t v18; // [esp+24h] [ebp-20h]
  CPPEH_RECORD ms_exc; // [esp+2Ch] [ebp-18h]

  v2 = lpMem;
  if ( !lpMem )
    return malloc(dwBytes);
  v4 = dwBytes;
  if ( dwBytes )
  {
    if ( dword_62030C48 == 3 )
    {
      while ( 1 )
      {
        v17 = 0;
        if ( v4 <= 0xFFFFFFE0 )
        {
          _lock(9);
          ms_exc.registration.TryLevel = 0;
          block = __sbh_find_block(lpMem);
          v16 = block;
          if ( block )
          {
            if ( v4 <= dword_62030C40 )
            {
              if ( __sbh_resize_block(block, lpMem, v4) )
              {
                v17 = lpMem;
              }
              else
              {
                v17 = (void *)__sbh_alloc_block(v4);
                if ( v17 )
                {
                  v6 = *((_DWORD *)lpMem - 1) - 1;
                  v18 = v6;
                  if ( v6 >= v4 )
                    v6 = v4;
                  memcpy_0(v17, lpMem, v6);
                  v16 = __sbh_find_block(lpMem);
                  sub_6201A8F6(v16, lpMem);
                }
              }
            }
            if ( !v17 )
            {
              if ( !v4 )
                v4 = 1;
              v4 = (v4 + 15) & 0xFFFFFFF0;
              v17 = HeapAlloc(hHeap, 0, v4);
              if ( v17 )
              {
                v7 = *((_DWORD *)lpMem - 1) - 1;
                v18 = v7;
                if ( v7 >= v4 )
                  v7 = v4;
                memcpy_0(v17, lpMem, v7);
                sub_6201A8F6(v16, lpMem);
              }
            }
          }
          ms_exc.registration.TryLevel = -1;
          _unlock(9);
          if ( !v16 )
          {
            if ( !v4 )
              v4 = 1;
            v4 = (v4 + 15) & 0xFFFFFFF0;
            v17 = HeapReAlloc(hHeap, 0, lpMem, v4);
          }
        }
        result = v17;
        if ( v17 || !dword_62030850 )
          break;
        if ( !_callnewh(v4) )
          return 0;
      }
    }
    else if ( dword_62030C48 == 2 )
    {
      if ( dwBytes <= 0xFFFFFFE0 )
        v4 = (dwBytes + 15) & 0xFFFFFFF0;
      while ( 1 )
      {
        v17 = 0;
        if ( v4 <= 0xFFFFFFE0 )
        {
          _lock(9);
          ms_exc.registration.TryLevel = 1;
          v8 = (unsigned __int8 *)sub_6201BA48(v2, &v12, &v15);
          v9 = v8;
          v14 = v8;
          if ( v8 )
          {
            if ( v4 < dword_6202F69C )
            {
              if ( sub_6201BE10(v12, v15, v8, v4 >> 4) )
              {
                v17 = lpMem;
              }
              else
              {
                v17 = (void *)sub_6201BAE4(v4 >> 4);
                if ( v17 )
                {
                  v10 = 16 * *v9;
                  v13 = v10;
                  if ( v10 >= v4 )
                    v10 = v4;
                  memcpy_0(v17, lpMem, v10);
                  sub_6201BA9F(v12, v15, v9);
                }
              }
              v2 = lpMem;
            }
            if ( !v17 )
            {
              v17 = HeapAlloc(hHeap, 0, v4);
              if ( v17 )
              {
                v11 = 16 * *v9;
                v13 = v11;
                if ( v11 >= v4 )
                  v11 = v4;
                memcpy_0(v17, v2, v11);
                sub_6201BA9F(v12, v15, v9);
              }
            }
          }
          else
          {
            v17 = HeapReAlloc(hHeap, 0, v2, v4);
          }
          ms_exc.registration.TryLevel = -1;
          _unlock(9);
        }
        result = v17;
        if ( v17 || !dword_62030850 )
          break;
        if ( !_callnewh(v4) )
          return 0;
      }
    }
    else
    {
      while ( 1 )
      {
        result = 0;
        if ( v4 <= 0xFFFFFFE0 )
        {
          if ( !v4 )
            v4 = 1;
          v4 = (v4 + 15) & 0xFFFFFFF0;
          result = HeapReAlloc(hHeap, 0, lpMem, v4);
        }
        if ( result || !dword_62030850 )
          break;
        if ( !_callnewh(v4) )
          return 0;
      }
    }
  }
  else
  {
    sub_62017455(lpMem);
    return 0;
  }
  return result;
}

/* ===== sub_62019EF6 ===== */
/* 62019EF6..62019FE4  238 B */
SIZE_T __cdecl sub_62019EF6(_DWORD *lpMem)
{
  int v1; // esi
  bool v2; // zf
  unsigned __int8 *v3; // eax
  _BYTE v5[4]; // [esp+Ch] [ebp-2Ch] BYREF
  unsigned __int8 *v6; // [esp+10h] [ebp-28h]
  _BYTE v7[4]; // [esp+14h] [ebp-24h] BYREF
  int v8; // [esp+18h] [ebp-20h]
  int block; // [esp+1Ch] [ebp-1Ch]
  CPPEH_RECORD ms_exc; // [esp+20h] [ebp-18h]

  if ( dword_62030C48 == 3 )
  {
    _lock(9);
    ms_exc.registration.TryLevel = 0;
    block = __sbh_find_block(lpMem);
    if ( block )
    {
      v1 = *(lpMem - 1) - 9;
      v8 = v1;
    }
    else
    {
      v1 = v8;
    }
    ms_exc.registration.TryLevel = -1;
    _unlock(9);
    v2 = block == 0;
  }
  else
  {
    if ( dword_62030C48 != 2 )
      return HeapSize(hHeap, 0, lpMem);
    _lock(9);
    ms_exc.registration.TryLevel = 1;
    v3 = (unsigned __int8 *)sub_6201BA48(lpMem, v5, v7);
    v6 = v3;
    if ( v3 )
    {
      v1 = 16 * *v3;
      v8 = v1;
    }
    else
    {
      v1 = v8;
    }
    ms_exc.registration.TryLevel = -1;
    _unlock(9);
    v2 = v6 == 0;
  }
  if ( v2 )
    return HeapSize(hHeap, 0, lpMem);
  return v1;
}

/* ===== __mtinitlocks ===== */
/* 62019FE4..6201A00D  41 B */
void _mtinitlocks()
{
  InitializeCriticalSection(lpCriticalSection);
  InitializeCriticalSection(off_6202D4E4);
  InitializeCriticalSection(off_6202D4D4);
  InitializeCriticalSection(off_6202D4B4);
}

/* ===== __mtdeletelocks ===== */
/* 6201A00D..6201A079  108 B */
void _mtdeletelocks()
{
  LPCRITICAL_SECTION *v0; // esi

  v0 = &dword_6202D4B0;
  do
  {
    if ( *v0 && v0 != &lpCriticalSection && v0 != &off_6202D4E4 && v0 != &off_6202D4D4 && v0 != &off_6202D4B4 )
    {
      DeleteCriticalSection(*v0);
      sub_62017455(*v0);
    }
    ++v0;
  }
  while ( (int)v0 < (int)&byte_6202D570 );
  DeleteCriticalSection(off_6202D4D4);
  DeleteCriticalSection(off_6202D4E4);
  DeleteCriticalSection(lpCriticalSection);
  DeleteCriticalSection(off_6202D4B4);
}

/* ===== __lock ===== */
/* 6201A079..6201A0DA  97 B */
void __cdecl _lock(int a1)
{
  LPCRITICAL_SECTION *v1; // esi
  struct _RTL_CRITICAL_SECTION *v2; // edi

  v1 = &dword_6202D4B0 + a1;
  if ( !*v1 )
  {
    v2 = (struct _RTL_CRITICAL_SECTION *)malloc(0x18u);
    if ( !v2 )
      _amsg_exit(0x11u);
    _lock(17);
    if ( *v1 )
    {
      sub_62017455(v2);
    }
    else
    {
      InitializeCriticalSection(v2);
      *v1 = v2;
    }
    _unlock(17);
  }
  EnterCriticalSection(*v1);
}

/* ===== __unlock ===== */
/* 6201A0DA..6201A0EF  21 B */
void __cdecl _unlock(int a1)
{
  LeaveCriticalSection(*(&dword_6202D4B0 + a1));
}

/* ===== nullsub_7 ===== */
/* 6201A106..6201A107  1 B */
void nullsub_7()
{
  ;
}

/* ===== __setmbcp ===== */
/* 6201A107..6201A2B4  429 B */
int __cdecl _setmbcp(int CodePage)
{
  UINT SystemCP; // eax
  UINT v2; // ebx
  int v3; // esi
  int v4; // edx
  int *v5; // eax
  BYTE *v6; // ecx
  BYTE v7; // dl
  unsigned int j; // eax
  int v9; // esi
  int *v10; // ebx
  int *i; // ecx
  unsigned __int8 v12; // dl
  unsigned int v13; // eax
  unsigned int v14; // edi
  char v15; // dl
  LCID v16; // eax
  int *v17; // esi
  unsigned int k; // eax
  _cpinfo CPInfo; // [esp+Ch] [ebp-18h] BYREF
  unsigned int v21; // [esp+20h] [ebp-4h]
  int CodePagea; // [esp+2Ch] [ebp+8h]

  _lock(25);
  SystemCP = getSystemCP(CodePage);
  v2 = SystemCP;
  CodePagea = SystemCP;
  if ( SystemCP == ::CodePage )
  {
LABEL_2:
    v3 = 0;
    goto LABEL_34;
  }
  if ( !SystemCP )
  {
LABEL_31:
    setSBCS();
LABEL_32:
    setSBUpLow();
    goto LABEL_2;
  }
  v4 = 0;
  v5 = &dword_6202D578;
  do
  {
    if ( *v5 == v2 )
    {
      v21 = 0;
      memset(&byte_62030D60, 0, 0x100u);
      v9 = 12 * v4;
      LOBYTE(dword_62030D64[63]) = 0;
      v10 = &dword_6202D588[12 * v4];
      do
      {
        for ( i = v10; *(_BYTE *)i; i = (int *)((char *)i + 2) )
        {
          v12 = *((_BYTE *)i + 1);
          if ( !v12 )
            break;
          v13 = *(unsigned __int8 *)i;
          v14 = v12;
          if ( v13 <= v12 )
          {
            v15 = byte_6202D570[v21];
            do
              byte_62030D61[v13++] |= v15;
            while ( v13 <= v14 );
          }
        }
        ++v21;
        v10 += 2;
      }
      while ( v21 < 4 );
      dword_62030C5C = 1;
      ::CodePage = CodePagea;
      v16 = CPtoLCID(CodePagea);
      v17 = &dword_6202D57C[v9];
      dword_62030C50[0] = *v17++;
      dword_62030C50[1] = *v17;
      dword_62030E64 = v16;
      dword_62030C50[2] = v17[1];
      goto LABEL_32;
    }
    v5 += 12;
    ++v4;
  }
  while ( (int)v5 < (int)dword_6202D668 );
  if ( GetCPInfo(v2, &CPInfo) )
  {
    dword_62030E64 = 0;
    memset(&byte_62030D60, 0, 0x100u);
    LOBYTE(dword_62030D64[63]) = 0;
    ::CodePage = v2;
    if ( CPInfo.MaxCharSize <= 1 )
    {
      dword_62030C5C = 0;
    }
    else
    {
      if ( CPInfo.LeadByte[0] )
      {
        v6 = &CPInfo.LeadByte[1];
        do
        {
          v7 = *v6;
          if ( !*v6 )
            break;
          for ( j = *(v6 - 1); j <= v7; ++j )
            byte_62030D61[j] |= 4u;
          v6 += 2;
        }
        while ( *(v6 - 1) );
      }
      for ( k = 1; k < 0xFF; ++k )
        byte_62030D61[k] |= 8u;
      dword_62030E64 = CPtoLCID(v2);
      dword_62030C5C = 1;
    }
    dword_62030C50[0] = 0;
    dword_62030C50[1] = 0;
    dword_62030C50[2] = 0;
    goto LABEL_32;
  }
  if ( dword_62030848 )
    goto LABEL_31;
  v3 = -1;
LABEL_34:
  _unlock(25);
  return v3;
}

/* ===== _getSystemCP ===== */
/* 6201A2B4..6201A2FE  74 B */
UINT __cdecl getSystemCP(UINT a1)
{
  UINT result; // eax

  result = a1;
  dword_62030848 = 0;
  switch ( a1 )
  {
    case 0xFFFFFFFE:
      dword_62030848 = 1;
      return GetOEMCP();
    case 0xFFFFFFFD:
      dword_62030848 = 1;
      return GetACP();
    case 0xFFFFFFFC:
      result = dword_6203099C;
      dword_62030848 = 1;
      break;
  }
  return result;
}

/* ===== _CPtoLCID ===== */
/* 6201A2FE..6201A331  51 B */
int __cdecl CPtoLCID(int a1)
{
  switch ( a1 )
  {
    case 932:
      return 1041;
    case 936:
      return 2052;
    case 949:
      return 1042;
    case 950:
      return 1028;
  }
  return 0;
}

/* ===== _setSBCS ===== */
/* 6201A331..6201A35A  41 B */
int setSBCS()
{
  int result; // eax

  memset(&byte_62030D60, 0, 0x100u);
  LOBYTE(dword_62030D64[63]) = 0;
  result = 0;
  CodePage = 0;
  dword_62030C5C = 0;
  dword_62030E64 = 0;
  dword_62030C50[0] = 0;
  dword_62030C50[1] = 0;
  dword_62030C50[2] = 0;
  return result;
}

/* ===== _setSBUpLow ===== */
/* 6201A35A..6201A4DF  389 B */
unsigned int setSBUpLow()
{
  unsigned int i; // eax
  BYTE v1; // al
  BYTE *v2; // edx
  unsigned int v3; // ecx
  unsigned int result; // eax
  WORD *j; // ecx
  char v6; // dl
  char v7; // cl
  WORD CharType[256]; // [esp+4h] [ebp-514h] BYREF
  CHAR v9[256]; // [esp+204h] [ebp-314h] BYREF
  CHAR DestStr[256]; // [esp+304h] [ebp-214h] BYREF
  CHAR SrcStr[256]; // [esp+404h] [ebp-114h] BYREF
  struct _cpinfo CPInfo; // [esp+504h] [ebp-14h] BYREF

  if ( GetCPInfo(CodePage, &CPInfo) )
  {
    for ( i = 0; i < 0x100; ++i )
      SrcStr[i] = i;
    v1 = CPInfo.LeadByte[0];
    SrcStr[0] = 32;
    if ( CPInfo.LeadByte[0] )
    {
      v2 = &CPInfo.LeadByte[1];
      do
      {
        v3 = *v2;
        if ( v1 <= v3 )
          memset(&SrcStr[v1], 0x20u, v3 - v1 + 1);
        v2 += 2;
        v1 = *(v2 - 1);
      }
      while ( v1 );
    }
    __crtGetStringTypeA(1u, SrcStr, 256, CharType, CodePage, dword_62030E64, 0);
    __crtLCMapStringA(dword_62030E64, 0x100u, SrcStr, 256, DestStr, 256, CodePage, 0);
    __crtLCMapStringA(dword_62030E64, 0x200u, SrcStr, 256, v9, 256, CodePage, 0);
    result = 0;
    for ( j = CharType; ; ++j )
    {
      if ( (*j & 1) != 0 )
      {
        byte_62030D61[result] |= 0x10u;
        v6 = DestStr[result];
      }
      else
      {
        if ( (*j & 2) == 0 )
        {
          byte_62030C60[result] = 0;
          goto LABEL_16;
        }
        byte_62030D61[result] |= 0x20u;
        v6 = v9[result];
      }
      byte_62030C60[result] = v6;
LABEL_16:
      if ( ++result >= 0x100 )
        return result;
    }
  }
  for ( result = 0; result < 0x100; ++result )
  {
    if ( result >= 0x41 && result <= 0x5A )
    {
      byte_62030D61[result] |= 0x10u;
      v7 = result + 32;
LABEL_22:
      byte_62030C60[result] = v7;
      continue;
    }
    if ( result >= 0x61 && result <= 0x7A )
    {
      byte_62030D61[result] |= 0x20u;
      v7 = result - 32;
      goto LABEL_22;
    }
    byte_62030C60[result] = 0;
  }
  return result;
}

/* ===== __getmbcp ===== */
/* 6201A4DF..6201A4EF  16 B */
int __cdecl _getmbcp()
{
  return dword_62030C5C != 0 ? CodePage : 0;
}

/* ===== ___initmbctable ===== */
/* 6201A4EF..6201A50B  28 B */
int __initmbctable()
{
  int result; // eax

  if ( !dword_62031E88 )
  {
    result = _setmbcp(-3);
    dword_62031E88 = 1;
  }
  return result;
}

/* ===== _strrchr ===== */
/* 6201A510..6201A537  39 B */
char *__cdecl strrchr(const char *Str, int Ch)
{
  unsigned int v2; // ecx
  const char *v3; // edi
  bool v4; // zf
  char *v5; // edi

  v2 = strlen(Str) + 1;
  v3 = &Str[v2 - 1];
  do
  {
    if ( !v2 )
      break;
    v4 = *v3-- == (unsigned __int8)Ch;
    --v2;
  }
  while ( !v4 );
  v5 = (char *)(v3 + 1);
  if ( *v5 == (_BYTE)Ch )
    return v5;
  else
    return 0;
}

/* ===== sub_6201A537 ===== */
/* 6201A537..6201A564  45 B */
char __cdecl sub_6201A537(int a1)
{
  HMODULE ModuleHandleA; // eax
  int v2; // ecx

  *(_DWORD *)a1 = 0;
  ModuleHandleA = GetModuleHandleA(0);
  if ( *(_WORD *)ModuleHandleA == 23117 )
  {
    v2 = *((_DWORD *)ModuleHandleA + 15);
    if ( v2 )
    {
      ModuleHandleA = (HMODULE)((char *)ModuleHandleA + v2);
      *(_BYTE *)a1 = *((_BYTE *)ModuleHandleA + 26);
      LOBYTE(ModuleHandleA) = *((_BYTE *)ModuleHandleA + 27);
      *(_BYTE *)(a1 + 1) = (_BYTE)ModuleHandleA;
    }
  }
  return (char)ModuleHandleA;
}

/* ===== sub_6201A564 ===== */
/* 6201A564..6201A6AC  328 B */
int sub_6201A564()
{
  int result; // eax
  CHAR *i; // ecx
  char v2; // al
  CHAR *v3; // eax
  CHAR *j; // ecx
  char v5; // al
  char *v6; // eax
  const char *v7; // eax
  const char *v8; // ecx
  CHAR Buffer[4240]; // [esp+4h] [ebp-122Ch] BYREF
  CHAR Filename[260]; // [esp+1094h] [ebp-19Ch] BYREF
  _OSVERSIONINFOA VersionInformation; // [esp+1198h] [ebp-98h] BYREF
  _BYTE v12[4]; // [esp+122Ch] [ebp-4h] BYREF

  VersionInformation.dwOSVersionInfoSize = 148;
  if ( GetVersionExA(&VersionInformation)
    && VersionInformation.dwPlatformId == 2
    && VersionInformation.dwMajorVersion >= 5 )
  {
    return 1;
  }
  if ( !GetEnvironmentVariableA("__MSVCRT_HEAP_SELECT", Buffer, 0x1090u) )
    goto LABEL_29;
  for ( i = Buffer; *i; ++i )
  {
    v2 = *i;
    if ( *i >= 97 && v2 <= 122 )
      *i = v2 - 32;
  }
  if ( !strncmp("__GLOBAL_HEAP_SELECTED", Buffer, 0x16u) )
  {
    v3 = Buffer;
  }
  else
  {
    GetModuleFileNameA(0, Filename, 0x104u);
    for ( j = Filename; *j; ++j )
    {
      v5 = *j;
      if ( *j >= 97 && v5 <= 122 )
        *j = v5 - 32;
    }
    v3 = strstr(Buffer, Filename);
  }
  if ( !v3 )
    goto LABEL_29;
  v6 = strchr(v3, 44);
  if ( !v6 )
    goto LABEL_29;
  v7 = v6 + 1;
  v8 = v7;
  while ( *v8 )
  {
    if ( *v8 == 59 )
      *v8 = 0;
    else
      ++v8;
  }
  result = strtol(v7, 0, 10);
  if ( result != 2 && result != 3 && result != 1 )
  {
LABEL_29:
    sub_6201A537((int)v12);
    return 3 - (v12[0] < 6u);
  }
  return result;
}

/* ===== sub_6201A6AC ===== */
/* 6201A6AC..6201A709  93 B */
int __cdecl sub_6201A6AC(int a1)
{
  int v1; // eax
  int v2; // eax

  hHeap = HeapCreate(a1 == 0, 0x1000u, 0);
  if ( !hHeap )
    return 0;
  v1 = sub_6201A564();
  dword_62030C48 = v1;
  if ( v1 == 3 )
  {
    v2 = __sbh_heap_init(1016);
  }
  else
  {
    if ( v1 != 2 )
      return 1;
    v2 = sub_6201B7EC();
  }
  if ( !v2 )
  {
    HeapDestroy(hHeap);
    return 0;
  }
  return 1;
}

/* ===== sub_6201A709 ===== */
/* 6201A709..6201A7B1  168 B */
BOOL sub_6201A709()
{
  int v0; // ebx
  LPVOID *v1; // esi
  _UNKNOWN **v2; // esi
  void *v3; // eax

  if ( dword_62030C48 == 3 )
  {
    v0 = 0;
    if ( dword_62030C38 > 0 )
    {
      v1 = (LPVOID *)((char *)lp + 12);
      do
      {
        VirtualFree(*v1, 0x100000u, 0x4000u);
        VirtualFree(*v1, 0, 0x8000u);
        HeapFree(hHeap, 0, v1[1]);
        v1 += 5;
        ++v0;
      }
      while ( v0 < dword_62030C38 );
    }
    HeapFree(hHeap, 0, lp);
  }
  else if ( dword_62030C48 == 2 )
  {
    v2 = &off_6202D678;
    do
    {
      v3 = v2[4];
      if ( v3 )
        VirtualFree(v3, 0, 0x8000u);
      v2 = (_UNKNOWN **)*v2;
    }
    while ( v2 != &off_6202D678 );
  }
  return HeapDestroy(hHeap);
}

/* ===== ___sbh_heap_init ===== */
/* 6201A883..6201A8CB  72 B */
int __cdecl __sbh_heap_init(int a1)
{
  int result; // eax

  result = (int)HeapAlloc(hHeap, 0, 0x140u);
  lp = (LPVOID)result;
  if ( result )
  {
    dword_62030C34 = 0;
    dword_62030C38 = 0;
    dword_62030C2C = result;
    dword_62030C40 = a1;
    dword_62030C24 = 16;
    return 1;
  }
  return result;
}

/* ===== ___sbh_find_block ===== */
/* 6201A8CB..6201A8F6  43 B */
char *__cdecl __sbh_find_block(int a1)
{
  char *result; // eax

  for ( result = (char *)lp; result < (char *)lp + 20 * dword_62030C38; result += 20 )
  {
    if ( (unsigned int)(a1 - *((_DWORD *)result + 3)) < 0x100000 )
      return result;
  }
  return 0;
}

/* ===== sub_6201A8F6 ===== */
/* 6201A8F6..6201AC1F  809 B */
_DWORD *__cdecl sub_6201A8F6(_DWORD *a1, int a2)
{
  _DWORD *result; // eax
  int *v3; // esi
  unsigned int v4; // edi
  int v5; // ecx
  char *v6; // ebx
  unsigned int v7; // edx
  _BYTE *v8; // ecx
  unsigned int v9; // ebx
  bool v10; // zf
  _BYTE *v11; // ecx
  unsigned int v12; // ebx
  unsigned int v13; // edx
  unsigned int v14; // ebx
  unsigned int v15; // esi
  unsigned int v16; // esi
  _DWORD *v17; // ecx
  LPVOID *v18; // eax
  _DWORD *v19; // [esp+Ch] [ebp-10h]
  int v20; // [esp+10h] [ebp-Ch]
  int v21; // [esp+14h] [ebp-8h]
  int v22; // [esp+18h] [ebp-4h]
  char *v23; // [esp+28h] [ebp+Ch]
  int *v24; // [esp+28h] [ebp+Ch]
  char v25; // [esp+2Bh] [ebp+Fh]

  result = (_DWORD *)a1[4];
  v3 = (int *)(a2 - 4);
  v4 = (unsigned int)(a2 - a1[3]) >> 15;
  v19 = &result[129 * v4 + 81];
  v5 = *(_DWORD *)(a2 - 4) - 1;
  v22 = v5;
  if ( (v5 & 1) == 0 )
  {
    v6 = (char *)v3 + v5;
    v20 = *(int *)((char *)v3 + v5);
    v21 = *(_DWORD *)(a2 - 8);
    v23 = (char *)v3 + v5;
    if ( (v20 & 1) == 0 )
    {
      v7 = (v20 >> 4) - 1;
      if ( v7 > 0x3F )
        v7 = 63;
      if ( *((_DWORD *)v6 + 1) == *((_DWORD *)v6 + 2) )
      {
        if ( v7 >= 0x20 )
        {
          v11 = (char *)result + v7 + 4;
          v12 = ~(0x80000000 >> (v7 - 32));
          result[v4 + 49] &= v12;
          v10 = (*v11)-- == 1;
          if ( v10 )
            a1[1] &= v12;
        }
        else
        {
          v8 = (char *)result + v7 + 4;
          v9 = ~(0x80000000 >> v7);
          result[v4 + 17] &= v9;
          v10 = (*v8)-- == 1;
          if ( v10 )
            *a1 &= v9;
        }
        v5 = v22;
        v6 = v23;
      }
      v5 += v20;
      *(_DWORD *)(*((_DWORD *)v6 + 2) + 4) = *((_DWORD *)v6 + 1);
      v22 = v5;
      *(_DWORD *)(*((_DWORD *)v23 + 1) + 8) = *((_DWORD *)v23 + 2);
    }
    v13 = (v5 >> 4) - 1;
    if ( v13 > 0x3F )
      v13 = 63;
    if ( (v21 & 1) != 0 )
    {
      v14 = (unsigned int)a1;
    }
    else
    {
      v24 = (int *)((char *)v3 - v21);
      v14 = (v21 >> 4) - 1;
      if ( v14 > 0x3F )
        v14 = 63;
      v22 = v21 + v5;
      v13 = ((v21 + v5) >> 4) - 1;
      if ( v13 > 0x3F )
        v13 = 63;
      if ( v14 != v13 )
      {
        if ( v24[1] == v24[2] )
        {
          if ( v14 >= 0x20 )
          {
            v16 = ~(0x80000000 >> (v14 - 32));
            result[v4 + 49] &= v16;
            v10 = (*((_BYTE *)result + v14 + 4))-- == 1;
            if ( v10 )
              a1[1] &= v16;
          }
          else
          {
            v15 = ~(0x80000000 >> v14);
            result[v4 + 17] &= v15;
            v10 = (*((_BYTE *)result + v14 + 4))-- == 1;
            if ( v10 )
              *a1 &= v15;
          }
        }
        *(_DWORD *)(v24[2] + 4) = v24[1];
        *(_DWORD *)(v24[1] + 8) = v24[2];
      }
      v3 = v24;
    }
    if ( (v21 & 1) != 0 || v14 != v13 )
    {
      v17 = &v19[2 * v13];
      v3[1] = v17[1];
      v3[2] = (int)v17;
      v17[1] = v3;
      *(_DWORD *)(v3[1] + 8) = v3;
      if ( v3[1] == v3[2] )
      {
        v25 = *((_BYTE *)result + v13 + 4);
        *((_BYTE *)result + v13 + 4) = v25 + 1;
        if ( v13 >= 0x20 )
        {
          if ( !v25 )
            a1[1] |= 0x80000000 >> (v13 - 32);
          result[v4 + 49] |= 0x80000000 >> (v13 - 32);
        }
        else
        {
          if ( !v25 )
            *a1 |= 0x80000000 >> v13;
          result[v4 + 17] |= 0x80000000 >> v13;
        }
      }
    }
    *v3 = v22;
    *(int *)((char *)v3 + v22 - 4) = v22;
    result += 129 * v4 + 81;
    v10 = (*v19)-- == 1;
    if ( v10 )
    {
      if ( dword_62030C34 )
      {
        VirtualFree((LPVOID)(*((_DWORD *)dword_62030C34 + 3) + (dword_62030C28 << 15)), 0x8000u, 0x4000u);
        *((_DWORD *)dword_62030C34 + 2) |= 0x80000000 >> dword_62030C28;
        *(_DWORD *)(*((_DWORD *)dword_62030C34 + 4) + 4 * dword_62030C28 + 196) = 0;
        --*(_BYTE *)(*((_DWORD *)dword_62030C34 + 4) + 67);
        v18 = (LPVOID *)dword_62030C34;
        if ( !*(_BYTE *)(*((_DWORD *)dword_62030C34 + 4) + 67) )
        {
          *((_DWORD *)dword_62030C34 + 1) &= ~1u;
          v18 = (LPVOID *)dword_62030C34;
        }
        if ( v18[2] == (LPVOID)-1 )
        {
          VirtualFree(v18[3], 0, 0x8000u);
          HeapFree(hHeap, 0, *((LPVOID *)dword_62030C34 + 4));
          memcpy(
            dword_62030C34,
            (char *)dword_62030C34 + 20,
            (size_t)lp + 20 * dword_62030C38 - (_DWORD)dword_62030C34 - 20);
          --dword_62030C38;
          if ( a1 > dword_62030C34 )
            a1 -= 5;
          dword_62030C2C = (int)lp;
        }
      }
      result = a1;
      dword_62030C28 = v4;
      dword_62030C34 = a1;
    }
  }
  return result;
}

/* ===== ___sbh_alloc_block ===== */
/* 6201AC1F..6201AF28  777 B */
_DWORD *__cdecl __sbh_alloc_block(int a1)
{
  int v1; // ecx
  unsigned int v2; // esi
  char *i; // ebx
  bool v4; // zf
  bool v5; // zf
  bool v6; // zf
  _DWORD *v8; // eax
  int v9; // edx
  _DWORD *v10; // ecx
  int v11; // edx
  int v12; // edi
  int v13; // ecx
  int *v14; // edx
  int v15; // ecx
  int v16; // esi
  unsigned int v17; // ebx
  _BYTE *v18; // edi
  unsigned int v19; // ebx
  _BYTE *v20; // edi
  int v21; // ebx
  _DWORD *v22; // ecx
  char v23; // cl
  _DWORD *v24; // edx
  int v25; // [esp+Ch] [ebp-14h]
  int v26; // [esp+Ch] [ebp-14h]
  signed int v27; // [esp+10h] [ebp-10h]
  unsigned int v28; // [esp+14h] [ebp-Ch]
  _DWORD *v29; // [esp+14h] [ebp-Ch]
  unsigned int v30; // [esp+18h] [ebp-8h]
  int v31; // [esp+18h] [ebp-8h]
  char *v32; // [esp+1Ch] [ebp-4h]
  int v33; // [esp+1Ch] [ebp-4h]
  char *v34; // [esp+28h] [ebp+8h]

  v32 = (char *)lp + 20 * dword_62030C38;
  v27 = (a1 + 23) & 0xFFFFFFF0;
  v1 = (v27 >> 4) - 1;
  if ( v1 >= 32 )
  {
    v2 = 0;
    v28 = 0;
    v30 = 0xFFFFFFFF >> ((v27 >> 4) - 33);
  }
  else
  {
    v2 = 0xFFFFFFFF >> v1;
    v30 = -1;
    v28 = 0xFFFFFFFF >> v1;
  }
  i = (char *)dword_62030C2C;
  v34 = (char *)dword_62030C2C;
  if ( dword_62030C2C < (unsigned int)lp + 20 * dword_62030C38 )
  {
    do
    {
      if ( v2 & *(_DWORD *)i | v30 & *((_DWORD *)i + 1) )
        break;
      i += 20;
      v34 = i;
    }
    while ( i < v32 );
  }
  if ( i == v32 )
  {
    for ( i = (char *)lp; ; i += 20 )
    {
      v4 = i == (char *)dword_62030C2C;
      v34 = i;
      if ( (unsigned int)i >= dword_62030C2C )
        break;
      if ( v2 & *(_DWORD *)i | v30 & *((_DWORD *)i + 1) )
      {
        v4 = i == (char *)dword_62030C2C;
        break;
      }
    }
    if ( v4 )
    {
      while ( 1 )
      {
        v5 = i == v32;
        if ( i >= v32 )
          break;
        if ( *((_DWORD *)i + 2) )
        {
          v5 = i == v32;
          break;
        }
        i += 20;
        v34 = i;
      }
      if ( v5 )
      {
        for ( i = (char *)lp; ; i += 20 )
        {
          v6 = i == (char *)dword_62030C2C;
          v34 = i;
          if ( (unsigned int)i >= dword_62030C2C )
            break;
          if ( *((_DWORD *)i + 2) )
          {
            v6 = i == (char *)dword_62030C2C;
            break;
          }
        }
        if ( v6 )
        {
          i = (char *)__sbh_alloc_new_region();
          v34 = i;
          if ( !i )
            return 0;
        }
      }
      **((_DWORD **)i + 4) = __sbh_alloc_new_group(i);
      if ( **((_DWORD **)i + 4) == -1 )
        return 0;
    }
  }
  dword_62030C2C = (int)i;
  v8 = (_DWORD *)*((_DWORD *)i + 4);
  v9 = *v8;
  v33 = *v8;
  if ( *v8 == -1 || !(v2 & v8[v9 + 17] | v30 & v8[v9 + 49]) )
  {
    v33 = 0;
    v10 = v8 + 17;
    v2 = v28;
    if ( !(v28 & v8[17] | v30 & v8[49]) )
    {
      do
      {
        v11 = v10[33];
        ++v33;
        ++v10;
      }
      while ( !(*v10 & v28 | v30 & v11) );
    }
    v9 = v33;
  }
  v12 = 0;
  v29 = &v8[129 * v9 + 81];
  v13 = v2 & v8[v9 + 17];
  if ( !v13 )
  {
    v13 = v30 & v8[v9 + 49];
    v12 = 32;
  }
  while ( v13 >= 0 )
  {
    v13 *= 2;
    ++v12;
  }
  v14 = (int *)v29[2 * v12 + 1];
  v31 = *v14 - v27;
  v15 = v31;
  v16 = (v31 >> 4) - 1;
  if ( v16 > 63 )
    v16 = 63;
  if ( v16 == v12 )
    goto LABEL_57;
  if ( v14[1] != v14[2] )
    goto LABEL_47;
  if ( v12 >= 32 )
  {
    v19 = 0x80000000 >> (v12 - 32);
    v20 = (char *)v8 + v12 + 4;
    v21 = ~v19;
    v8[v33 + 49] &= v21;
    v4 = (*v20)-- == 1;
    v26 = v21;
    if ( v4 )
    {
      i = v34;
      *((_DWORD *)v34 + 1) &= v26;
      goto LABEL_47;
    }
  }
  else
  {
    v17 = 0x80000000 >> v12;
    v18 = (char *)v8 + v12 + 4;
    v25 = ~v17;
    v8[v33 + 17] &= ~v17;
    v4 = (*v18)-- == 1;
    if ( v4 )
    {
      i = v34;
      *(_DWORD *)v34 &= v25;
      goto LABEL_47;
    }
  }
  i = v34;
LABEL_47:
  *(_DWORD *)(v14[2] + 4) = v14[1];
  *(_DWORD *)(v14[1] + 8) = v14[2];
  if ( v31 )
  {
    v22 = &v29[2 * v16];
    v14[1] = v22[1];
    v14[2] = (int)v22;
    v22[1] = v14;
    *(_DWORD *)(v14[1] + 8) = v14;
    if ( v14[1] == v14[2] )
    {
      v23 = *((_BYTE *)v8 + v16 + 4);
      if ( v16 >= 32 )
      {
        *((_BYTE *)v8 + v16 + 4) = v23 + 1;
        if ( !v23 )
          *((_DWORD *)i + 1) |= 0x80000000 >> (v16 - 32);
        v8[v33 + 49] |= 0x80000000 >> (v16 - 32);
      }
      else
      {
        *((_BYTE *)v8 + v16 + 4) = v23 + 1;
        if ( !v23 )
          *(_DWORD *)i |= 0x80000000 >> v16;
        v8[v33 + 17] |= 0x80000000 >> v16;
      }
    }
    v15 = v31;
LABEL_57:
    if ( v15 )
    {
      *v14 = v15;
      *(int *)((char *)v14 + v15 - 4) = v15;
    }
    goto LABEL_60;
  }
  v15 = 0;
LABEL_60:
  v24 = (int *)((char *)v14 + v15);
  *v24 = v27 + 1;
  *(_DWORD *)((char *)v24 + v27 - 4) = v27 + 1;
  v4 = (*v29)++ == 0;
  if ( v4 && i == dword_62030C34 && v33 == dword_62030C28 )
    dword_62030C34 = 0;
  *v8 = v33;
  return v24 + 1;
}

/* ===== ___sbh_alloc_new_region ===== */
/* 6201AF28..6201AFD9  177 B */
char *__sbh_alloc_new_region()
{
  int v0; // eax
  void *v1; // eax
  char *v2; // esi
  LPVOID v3; // eax
  LPVOID v4; // eax

  v0 = dword_62030C38;
  if ( dword_62030C38 == dword_62030C24 )
  {
    v1 = HeapReAlloc(hHeap, 0, lp, 4 * (5 * dword_62030C24 + 80));
    if ( !v1 )
      return 0;
    dword_62030C24 += 16;
    lp = v1;
    v0 = dword_62030C38;
  }
  v2 = (char *)lp + 20 * v0;
  v3 = HeapAlloc(hHeap, 8u, 0x41C4u);
  *((_DWORD *)v2 + 4) = v3;
  if ( !v3 )
    return 0;
  v4 = VirtualAlloc(0, 0x100000u, 0x2000u, 4u);
  *((_DWORD *)v2 + 3) = v4;
  if ( !v4 )
  {
    HeapFree(hHeap, 0, *((LPVOID *)v2 + 4));
    return 0;
  }
  *((_DWORD *)v2 + 2) = -1;
  *(_DWORD *)v2 = 0;
  *((_DWORD *)v2 + 1) = 0;
  ++dword_62030C38;
  **((_DWORD **)v2 + 4) = -1;
  return v2;
}

/* ===== ___sbh_alloc_new_group ===== */
/* 6201AFD9..6201B0D4  251 B */
int __cdecl __sbh_alloc_new_group(_DWORD *a1)
{
  int v1; // esi
  int v2; // eax
  int v3; // ebx
  int v4; // edx
  int v5; // eax
  _DWORD *v6; // edi
  _DWORD *v8; // eax

  v1 = a1[4];
  v2 = a1[2];
  v3 = 0;
  while ( v2 >= 0 )
  {
    v2 *= 2;
    ++v3;
  }
  v4 = 63;
  v5 = 516 * v3 + v1 + 324;
  do
  {
    *(_DWORD *)(v5 + 8) = v5;
    *(_DWORD *)(v5 + 4) = v5;
    v5 += 8;
    --v4;
  }
  while ( v4 );
  v6 = (_DWORD *)(a1[3] + (v3 << 15));
  if ( !VirtualAlloc(v6, 0x8000u, 0x1000u, 4u) )
    return -1;
  if ( v6 < v6 + 7168 )
  {
    v8 = v6 + 4;
    do
    {
      *(v8 - 2) = -1;
      v8[1019] = -1;
      *(v8 - 1) = 4080;
      *v8 = v8 + 1023;
      v8[1] = v8 - 1025;
      v8[1018] = 4080;
      v8 += 1024;
    }
    while ( v8 - 4 <= v6 + 7168 );
  }
  *(_DWORD *)(516 * v3 + v1 + 832) = v6 + 3;
  v6[5] = 516 * v3 + v1 + 828;
  *(_DWORD *)(516 * v3 + v1 + 836) = v6 + 7171;
  v6[7172] = 516 * v3 + v1 + 828;
  *(_DWORD *)(v1 + 4 * v3 + 68) = 0;
  *(_DWORD *)(v1 + 4 * v3 + 196) = 1;
  if ( (*(_BYTE *)(v1 + 67))++ == 0 )
    a1[1] |= 1u;
  a1[2] &= ~(0x80000000 >> v3);
  return v3;
}

/* ===== ___sbh_resize_block ===== */
/* 6201B0D4..6201B3CA  758 B */
int __cdecl __sbh_resize_block(_DWORD *a1, int a2, int a3)
{
  int v3; // eax
  signed int v4; // esi
  unsigned int v5; // edx
  int v6; // ecx
  int v7; // ebx
  int v8; // edi
  unsigned int v9; // ecx
  unsigned int v10; // ebx
  _BYTE *v11; // ecx
  int v12; // ebx
  bool v13; // zf
  unsigned int v14; // ebx
  _BYTE *v15; // ecx
  int v16; // ebx
  unsigned int v17; // edi
  int v18; // ecx
  _DWORD *v19; // eax
  char v20; // cl
  int v21; // edx
  int *v22; // eax
  int v24; // ecx
  int *v25; // ebx
  unsigned int v26; // esi
  unsigned int v27; // esi
  unsigned int v28; // ebx
  _BYTE *v29; // esi
  int v30; // ebx
  _BYTE *v31; // ecx
  unsigned int v32; // ebx
  unsigned int v33; // ecx
  _DWORD *v34; // eax
  char v35; // cl
  int v36; // [esp+Ch] [ebp-Ch]
  int v37; // [esp+10h] [ebp-8h]
  int v38; // [esp+14h] [ebp-4h]
  int v39; // [esp+14h] [ebp-4h]
  int *v40; // [esp+24h] [ebp+Ch]
  char v41; // [esp+27h] [ebp+Fh]
  int v42; // [esp+28h] [ebp+10h]
  unsigned int v43; // [esp+28h] [ebp+10h]
  int v44; // [esp+28h] [ebp+10h]
  char v45; // [esp+2Bh] [ebp+13h]

  v3 = a1[4];
  v4 = (a3 + 23) & 0xFFFFFFF0;
  v5 = (unsigned int)(a2 - a1[3]) >> 15;
  v36 = 516 * v5 + v3 + 324;
  v6 = *(_DWORD *)(a2 - 4) - 1;
  v42 = v6;
  v7 = *(_DWORD *)(v6 + a2 - 4);
  v8 = v6 + a2 - 4;
  v38 = v7;
  if ( v4 <= v6 )
  {
    if ( v4 < v6 )
    {
      v44 = v6 - v4;
      v24 = v4 + 1;
      *(_DWORD *)(a2 - 4) = v4 + 1;
      v25 = (int *)(a2 + v4 - 4);
      v40 = v25;
      v26 = (v44 >> 4) - 1;
      *(v25 - 1) = v24;
      if ( v26 > 0x3F )
        v26 = 63;
      if ( (v38 & 1) == 0 )
      {
        v27 = (v38 >> 4) - 1;
        if ( v27 > 0x3F )
          v27 = 63;
        if ( *(_DWORD *)(v8 + 4) == *(_DWORD *)(v8 + 8) )
        {
          if ( v27 >= 0x20 )
          {
            v31 = (_BYTE *)(v27 + v3 + 4);
            v32 = ~(0x80000000 >> (v27 - 32));
            *(_DWORD *)(v3 + 4 * v5 + 196) &= v32;
            v13 = (*v31)-- == 1;
            if ( v13 )
              a1[1] &= v32;
          }
          else
          {
            v28 = 0x80000000 >> v27;
            v29 = (_BYTE *)(v27 + v3 + 4);
            v30 = ~v28;
            *(_DWORD *)(v3 + 4 * v5 + 68) &= v30;
            v13 = (*v29)-- == 1;
            if ( v13 )
              *a1 &= v30;
          }
          v25 = v40;
        }
        *(_DWORD *)(*(_DWORD *)(v8 + 8) + 4) = *(_DWORD *)(v8 + 4);
        *(_DWORD *)(*(_DWORD *)(v8 + 4) + 8) = *(_DWORD *)(v8 + 8);
        v44 += v38;
        v26 = (v44 >> 4) - 1;
        if ( v26 > 0x3F )
          v26 = 63;
      }
      v33 = v36 + 8 * v26;
      v25[1] = *(_DWORD *)(v33 + 4);
      v25[2] = v33;
      *(_DWORD *)(v33 + 4) = v25;
      *(_DWORD *)(v25[1] + 8) = v25;
      if ( v25[1] == v25[2] )
      {
        v41 = *(_BYTE *)(v26 + v3 + 4);
        *(_BYTE *)(v26 + v3 + 4) = v41 + 1;
        if ( v26 >= 0x20 )
        {
          if ( !v41 )
            a1[1] |= 0x80000000 >> (v26 - 32);
          v34 = (_DWORD *)(v3 + 4 * v5 + 196);
          v35 = v26 - 32;
        }
        else
        {
          if ( !v41 )
            *a1 |= 0x80000000 >> v26;
          v34 = (_DWORD *)(v3 + 4 * v5 + 68);
          v35 = v26;
        }
        *v34 |= 0x80000000 >> v35;
      }
      *v25 = v44;
      *(int *)((char *)v25 + v44 - 4) = v44;
    }
  }
  else
  {
    if ( (v7 & 1) != 0 || v4 > v6 + v7 )
      return 0;
    v9 = (v7 >> 4) - 1;
    v37 = v9;
    if ( v9 > 0x3F )
    {
      v9 = 63;
      v37 = 63;
    }
    if ( *(_DWORD *)(v8 + 4) == *(_DWORD *)(v8 + 8) )
    {
      if ( v9 >= 0x20 )
      {
        v14 = 0x80000000 >> (v9 - 32);
        v15 = (_BYTE *)(v37 + v3 + 4);
        v16 = ~v14;
        *(_DWORD *)(v3 + 4 * v5 + 196) &= v16;
        v13 = (*v15)-- == 1;
        if ( v13 )
          a1[1] &= v16;
      }
      else
      {
        v10 = 0x80000000 >> v9;
        v11 = (_BYTE *)(v37 + v3 + 4);
        v12 = ~v10;
        *(_DWORD *)(v3 + 4 * v5 + 68) &= v12;
        v13 = (*v11)-- == 1;
        if ( v13 )
          *a1 &= v12;
      }
    }
    *(_DWORD *)(*(_DWORD *)(v8 + 8) + 4) = *(_DWORD *)(v8 + 4);
    *(_DWORD *)(*(_DWORD *)(v8 + 4) + 8) = *(_DWORD *)(v8 + 8);
    v39 = v42 - v4 + v38;
    if ( v39 <= 0 )
    {
      v21 = a2;
    }
    else
    {
      v17 = (v39 >> 4) - 1;
      v18 = a2 + v4 - 4;
      if ( v17 > 0x3F )
        v17 = 63;
      v43 = v36 + 8 * v17;
      *(_DWORD *)(a2 + v4) = *(_DWORD *)(v43 + 4);
      *(_DWORD *)(v18 + 8) = v43;
      *(_DWORD *)(v43 + 4) = v18;
      *(_DWORD *)(*(_DWORD *)(a2 + v4) + 8) = a2 + v4 - 4;
      if ( *(_DWORD *)(a2 + v4) == *(_DWORD *)(a2 + v4 - 4 + 8) )
      {
        v45 = *(_BYTE *)(v17 + v3 + 4);
        *(_BYTE *)(v17 + v3 + 4) = v45 + 1;
        if ( v17 >= 0x20 )
        {
          if ( !v45 )
            a1[1] |= 0x80000000 >> (v17 - 32);
          v19 = (_DWORD *)(v3 + 4 * v5 + 196);
          v20 = v17 - 32;
        }
        else
        {
          if ( !v45 )
            *a1 |= 0x80000000 >> v17;
          v19 = (_DWORD *)(v3 + 4 * v5 + 68);
          v20 = v17;
        }
        *v19 |= 0x80000000 >> v20;
      }
      v21 = a2;
      v22 = (int *)(a2 + v4 - 4);
      *v22 = v39;
      *(int *)((char *)v22 + v39 - 4) = v39;
    }
    *(_DWORD *)(v21 - 4) = v4 + 1;
    *(_DWORD *)(v21 + v4 - 8) = v4 + 1;
  }
  return 1;
}

/* ===== ___sbh_heap_check ===== */
/* 6201B49B..6201B7CA  815 B */
int __sbh_heap_check()
{
  _DWORD *v1; // ebx
  _DWORD *v2; // esi
  void *v3; // eax
  _DWORD *v4; // esi
  int v5; // ebx
  _DWORD *v6; // edx
  int *v7; // esi
  int v8; // ecx
  int v9; // edi
  int v10; // eax
  _DWORD *v11; // eax
  int *v12; // esi
  unsigned int v13; // eax
  unsigned int v14; // edx
  _DWORD *v15; // ecx
  unsigned int v16; // edx
  int v17; // ecx
  unsigned int v18; // eax
  _DWORD v20[64]; // [esp+Ch] [ebp-13Ch] BYREF
  _DWORD *v21; // [esp+10Ch] [ebp-3Ch]
  _DWORD *v22; // [esp+110h] [ebp-38h]
  int *v23; // [esp+114h] [ebp-34h]
  int v24; // [esp+118h] [ebp-30h]
  int v25; // [esp+11Ch] [ebp-2Ch]
  int *v26; // [esp+120h] [ebp-28h]
  int v27; // [esp+124h] [ebp-24h]
  int v28; // [esp+128h] [ebp-20h]
  int v29; // [esp+12Ch] [ebp-1Ch]
  int v30; // [esp+130h] [ebp-18h]
  int v31; // [esp+134h] [ebp-14h]
  int v32; // [esp+138h] [ebp-10h]
  LPVOID lp; // [esp+13Ch] [ebp-Ch]
  int v34; // [esp+140h] [ebp-8h]
  _DWORD *v35; // [esp+144h] [ebp-4h]

  if ( IsBadWritePtr(::lp, 20 * dword_62030C38) )
    return -1;
  v1 = ::lp;
  v22 = ::lp;
  v28 = 0;
  if ( dword_62030C38 <= 0 )
    return 0;
  while ( 2 )
  {
    v2 = (_DWORD *)v1[4];
    if ( !IsBadWritePtr(v2, 0x41C4u) )
    {
      v3 = (void *)v1[3];
      v25 = 0;
      lp = v3;
      v26 = v2 + 81;
      v4 = v2 + 49;
      v31 = v1[2];
      v30 = 0;
      v24 = 0;
      v21 = v4;
      do
      {
        v27 = 0;
        v29 = 0;
        v35 = 0;
        memset(v20, 0, sizeof(v20));
        if ( v31 >= 0 )
        {
          if ( IsBadWritePtr(lp, 0x8000u) )
            return -4;
          v5 = 0;
          v6 = (char *)lp + 4092;
          while ( 2 )
          {
            v7 = v6 - 1020;
            if ( *(v6 - 1021) != -1 || *v6 != -1 )
              return -5;
            do
            {
              v8 = *v7;
              v9 = *v7;
              if ( (*v7 & 1) != 0 )
              {
                if ( --v8 > 1024 )
                  return -6;
                v35 = (_DWORD *)((char *)v35 + 1);
              }
              else
              {
                v10 = (v8 >> 4) - 1;
                if ( v10 > 63 )
                  v10 = 63;
                ++v20[v10];
              }
              if ( v8 < 16 || (v8 & 0xF) != 0 || v8 > 4080 )
                return -7;
              v11 = (int *)((char *)v7 + v8);
              if ( *(int *)((char *)v7 + v8 - 4) != v9 )
                return -8;
              v7 = (int *)((char *)v7 + v8);
            }
            while ( v11 < v6 );
            if ( v11 != v6 )
              return -8;
            v6 += 1024;
            if ( ++v5 < 8 )
              continue;
            break;
          }
          v12 = v26;
          if ( (_DWORD *)*v26 != v35 )
            return -9;
          v34 = 0;
          v35 = v20;
          while ( 1 )
          {
            v13 = v12[1];
            v32 = 0;
            v14 = (unsigned int)v12;
            v23 = v12;
            if ( (int *)v13 != v12 )
            {
              do
              {
                if ( v32 == *v35 )
                  break;
                if ( v13 < (unsigned int)lp || v13 >= (unsigned int)lp + 0x8000 )
                  return -10;
                v15 = (_DWORD *)((v13 & 0xFFFFF000) + 12);
                v16 = (v13 & 0xFFFFF000) + 4092;
                do
                {
                  if ( v15 == (_DWORD *)v13 )
                    break;
                  v15 = (_DWORD *)((char *)v15 + (*v15 & 0xFFFFFFFE));
                }
                while ( v15 != (_DWORD *)v16 );
                if ( v15 == (_DWORD *)v16 )
                  return -11;
                v17 = (*(int *)v13 >> 4) - 1;
                if ( v17 > 63 )
                  v17 = 63;
                if ( v17 != v34 )
                  return -12;
                if ( *(int **)(v13 + 8) != v23 )
                  return -13;
                ++v32;
                v14 = v13;
                v13 = *(_DWORD *)(v13 + 4);
                v23 = (int *)v14;
              }
              while ( (int *)v13 != v12 );
              if ( v32 )
              {
                if ( v34 >= 32 )
                {
                  v18 = 0x80000000 >> (v34 - 32);
                  v29 |= v18;
                  v30 |= v18;
                }
                else
                {
                  v27 |= 0x80000000 >> v34;
                  v25 |= 0x80000000 >> v34;
                }
              }
            }
            if ( *(int **)(v14 + 4) != v12 || v32 != *v35 )
              return -14;
            if ( v12[2] != v14 )
              return -15;
            ++v34;
            ++v35;
            v12 += 2;
            if ( v34 >= 64 )
            {
              v4 = v21;
              v1 = v22;
              break;
            }
          }
        }
        if ( v27 != *(v4 - 32) || v29 != *v4 )
          return -16;
        lp = (char *)lp + 0x8000;
        v26 += 129;
        v31 *= 2;
        ++v24;
        v21 = ++v4;
      }
      while ( v24 < 32 );
      if ( v25 != *v1 || v30 != v1[1] )
        return -17;
      v1 += 5;
      ++v28;
      v22 = v1;
      if ( v28 < dword_62030C38 )
        continue;
      return 0;
    }
    break;
  }
  return -2;
}

/* ===== sub_6201B7CA ===== */
/* 6201B7CA..6201B7D0  6 B */
int sub_6201B7CA()
{
  return dword_6202F69C;
}

/* ===== sub_6201B7EC ===== */
/* 6201B7EC..6201B930  324 B */
int *sub_6201B7EC()
{
  int *v0; // esi
  _DWORD *v1; // eax
  _DWORD *v2; // edi
  int *v3; // eax
  int v4; // ebp
  int v5; // edx

  if ( dword_6202D688 == -1 )
  {
    v0 = (int *)&off_6202D678;
  }
  else
  {
    v0 = (int *)HeapAlloc(hHeap, 0, 0x2020u);
    if ( !v0 )
      return 0;
  }
  v1 = VirtualAlloc(0, 0x400000u, 0x2000u, 4u);
  v2 = v1;
  if ( !v1 )
  {
LABEL_19:
    if ( v0 != (int *)&off_6202D678 )
      HeapFree(hHeap, 0, v0);
    return 0;
  }
  if ( !VirtualAlloc(v1, 0x10000u, 0x1000u, 4u) )
  {
    VirtualFree(v2, 0, 0x8000u);
    goto LABEL_19;
  }
  if ( v0 == (int *)&off_6202D678 )
  {
    if ( !off_6202D678 )
      off_6202D678 = &off_6202D678;
    if ( !lpMem )
      lpMem = &off_6202D678;
  }
  else
  {
    *v0 = (int)&off_6202D678;
    v0[1] = (int)lpMem;
    lpMem = v0;
    *(_DWORD *)v0[1] = v0;
  }
  v0[5] = (int)(v2 + 0x100000);
  v3 = v0 + 6;
  v0[3] = (int)(v0 + 38);
  v0[4] = (int)v2;
  v0[2] = (int)(v0 + 6);
  v4 = 0;
  do
  {
    v5 = v4++ >= 16 ? -1 : 240;
    *v3 = v5;
    v3[1] = 241;
    v3 += 2;
  }
  while ( v4 < 1024 );
  memset(v2, 0, 0x10000u);
  while ( (unsigned int)v2 < v0[4] + 0x10000 )
  {
    *((_BYTE *)v2 + 248) = -1;
    *v2 = v2 + 2;
    v2[1] = 240;
    v2 += 1024;
  }
  return v0;
}

/* ===== sub_6201B930 ===== */
/* 6201B930..6201B986  86 B */
_UNKNOWN **__cdecl sub_6201B930(LPVOID *lpMem)
{
  _UNKNOWN **result; // eax

  result = (_UNKNOWN **)VirtualFree(lpMem[4], 0, 0x8000u);
  if ( off_6202F698 == (_UNKNOWN **)lpMem )
  {
    result = (_UNKNOWN **)lpMem[1];
    off_6202F698 = result;
  }
  if ( lpMem == (LPVOID *)&off_6202D678 )
  {
    dword_6202D688 = -1;
  }
  else
  {
    *(_DWORD *)lpMem[1] = *lpMem;
    *((_DWORD *)*lpMem + 1) = lpMem[1];
    return (_UNKNOWN **)HeapFree(hHeap, 0, lpMem);
  }
  return result;
}

/* ===== sub_6201B986 ===== */
/* 6201B986..6201BA48  194 B */
void __cdecl sub_6201B986(int a1)
{
  _DWORD *v1; // esi
  _DWORD *v2; // edi
  int i; // ebx
  unsigned int v4; // eax
  _DWORD *v5; // ecx
  _DWORD *v6; // eax
  int j; // edx
  int v8; // [esp+Ch] [ebp-4h]

  v1 = lpMem;
  do
  {
    if ( v1[4] != -1 )
    {
      v8 = 0;
      v2 = v1 + 2052;
      for ( i = 4190208; i >= 0; i -= 4096 )
      {
        if ( *v2 == 240 && VirtualFree((LPVOID)(v1[4] + i), 0x1000u, 0x4000u) )
        {
          *v2 = -1;
          --dword_6203084C;
          v4 = v1[3];
          if ( !v4 || v4 > (unsigned int)v2 )
            v1[3] = v2;
          ++v8;
          if ( !--a1 )
            break;
        }
        v2 -= 2;
      }
      v5 = v1;
      v1 = (_DWORD *)v1[1];
      if ( v8 && v5[6] == -1 )
      {
        v6 = v5 + 8;
        for ( j = 1; j < 1024; ++j )
        {
          if ( *v6 != -1 )
            break;
          v6 += 2;
        }
        if ( j == 1024 )
          sub_6201B930((LPVOID *)v5);
      }
    }
  }
  while ( v1 != lpMem && a1 > 0 );
}

/* ===== sub_6201BA48 ===== */
/* 6201BA48..6201BA9F  87 B */
unsigned int __cdecl sub_6201BA48(unsigned int a1, _DWORD *a2, unsigned int *a3)
{
  _UNKNOWN **v3; // ecx

  v3 = &off_6202D678;
  while ( a1 <= (unsigned int)v3[4] || a1 >= (unsigned int)v3[5] )
  {
    v3 = (_UNKNOWN **)*v3;
    if ( v3 == &off_6202D678 )
      return 0;
  }
  if ( (a1 & 0xF) == 0 && (a1 & 0xFFF) >= 0x100 )
  {
    *a2 = v3;
    *a3 = a1 & 0xFFFFF000;
    return ((int)(a1 - (a1 & 0xFFFFF000) - 256) >> 4) + (a1 & 0xFFFFF000) + 8;
  }
  return 0;
}

/* ===== sub_6201BA9F ===== */
/* 6201BA9F..6201BAE4  69 B */
void __cdecl sub_6201BA9F(int a1, int a2, _BYTE *a3)
{
  _DWORD *v3; // eax
  bool v4; // zf

  v3 = (_DWORD *)(a1 + 8 * ((a2 - *(_DWORD *)(a1 + 16)) >> 12) + 24);
  *v3 += (unsigned __int8)*a3;
  *a3 = 0;
  v4 = *v3 == 240;
  v3[1] = 241;
  if ( v4 && ++dword_6203084C == 32 )
    sub_6201B986(16);
}

/* ===== sub_6201BAE4 ===== */
/* 6201BAE4..6201BCEC  520 B */
_DWORD *__cdecl sub_6201BAE4(unsigned int a1)
{
  char *v1; // esi
  char *v2; // edx
  char *v3; // edi
  char *v4; // eax
  unsigned int v5; // ebx
  _DWORD *result; // eax
  char *v7; // edi
  _DWORD *v8; // ebx
  _DWORD *v9; // eax
  _DWORD *i; // esi
  _DWORD *v11; // ecx
  _DWORD *v12; // eax
  _UNKNOWN **v13; // eax
  bool v14; // cf
  int *v15; // eax
  int v16; // ecx
  unsigned int Val; // [esp+Ch] [ebp-8h]
  char *v18; // [esp+10h] [ebp-4h]
  char *v19; // [esp+10h] [ebp-4h]
  int v20; // [esp+10h] [ebp-4h]

  v1 = (char *)off_6202F698;
  do
  {
    v2 = (char *)*((_DWORD *)v1 + 4);
    if ( v2 == (char *)-1 )
    {
      v5 = a1;
    }
    else
    {
      v3 = (char *)*((_DWORD *)v1 + 2);
      v4 = &v2[4096 * ((v3 - v1 - 24) >> 3)];
      v18 = v4;
      if ( v3 < v1 + 8216 )
      {
        while ( 1 )
        {
          v5 = a1;
          if ( *(_DWORD *)v3 >= (signed int)a1 && *((_DWORD *)v3 + 1) > a1 )
          {
            result = (_DWORD *)sub_6201BCEC(v4, *(_DWORD *)v3, a1);
            if ( result )
            {
LABEL_21:
              off_6202F698 = (_UNKNOWN **)v1;
              *(_DWORD *)v3 -= v5;
              *((_DWORD *)v1 + 2) = v3;
              return result;
            }
            v4 = v18;
            *((_DWORD *)v3 + 1) = a1;
          }
          v3 += 8;
          v4 += 4096;
          v18 = v4;
          if ( v3 >= v1 + 8216 )
            goto LABEL_11;
        }
      }
      v5 = a1;
LABEL_11:
      v3 = v1 + 24;
      Val = *((_DWORD *)v1 + 2);
      v19 = (char *)*((_DWORD *)v1 + 4);
      if ( (unsigned int)(v1 + 24) < Val )
      {
        do
        {
          if ( *(_DWORD *)v3 >= (signed int)v5 && *((_DWORD *)v3 + 1) > v5 )
          {
            result = (_DWORD *)sub_6201BCEC(v19, *(_DWORD *)v3, v5);
            if ( result )
              goto LABEL_21;
            *((_DWORD *)v3 + 1) = v5;
          }
          v19 += 4096;
          v3 += 8;
        }
        while ( (unsigned int)v3 < Val );
      }
    }
    v1 = *(char **)v1;
  }
  while ( v1 != (char *)off_6202F698 );
  v7 = (char *)&off_6202D678;
  while ( *((_DWORD *)v7 + 4) == -1 || !*((_DWORD *)v7 + 3) )
  {
    v7 = *(char **)v7;
    if ( v7 == (char *)&off_6202D678 )
    {
      v15 = sub_6201B7EC();
      if ( v15 )
      {
        v16 = v15[4];
        *(_BYTE *)(v16 + 8) = v5;
        off_6202F698 = (_UNKNOWN **)v15;
        *(_DWORD *)v16 = v16 + v5 + 8;
        *(_DWORD *)(v16 + 4) = 240 - v5;
        v15[6] -= (unsigned __int8)v5;
        return (_DWORD *)(v16 + 256);
      }
      return 0;
    }
  }
  v8 = (_DWORD *)*((_DWORD *)v7 + 3);
  v20 = 0;
  v9 = v8;
  for ( i = (_DWORD *)(*((_DWORD *)v7 + 4) + (((char *)v8 - v7 - 24) >> 3 << 12)); *v9 == -1; ++v20 )
  {
    if ( v20 >= 16 )
      break;
    v9 += 2;
  }
  if ( VirtualAlloc(i, v20 << 12, 0x1000u, 4u) != i )
    return 0;
  v11 = v8;
  if ( v20 > 0 )
  {
    v12 = i + 1;
    do
    {
      *((_BYTE *)v12 + 244) = -1;
      *(v12 - 1) = v12 + 1;
      *v12 = 240;
      *v11 = 240;
      v11[1] = 241;
      v12 += 1024;
      v11 += 2;
      --v20;
    }
    while ( v20 );
  }
  off_6202F698 = (_UNKNOWN **)v7;
  v13 = (_UNKNOWN **)(v7 + 8216);
  while ( 1 )
  {
    v14 = v11 < v13;
    if ( v11 >= v13 )
      break;
    if ( *v11 == -1 )
    {
      v14 = v11 < v13;
      break;
    }
    v11 += 2;
  }
  *((_DWORD *)v7 + 3) = v14 ? v11 : 0;
  *((_BYTE *)i + 8) = a1;
  *((_DWORD *)v7 + 2) = v8;
  *v8 -= a1;
  i[1] -= a1;
  result = i + 64;
  *i = (char *)i + a1 + 8;
  return result;
}

/* ===== sub_6201BCEC ===== */
/* 6201BCEC..6201BE10  292 B */
int __cdecl sub_6201BCEC(int a1, unsigned int a2, unsigned int a3)
{
  unsigned int v4; // esi
  _BYTE *v5; // edi
  unsigned int v6; // ebx
  _BYTE *v7; // eax
  _BYTE *v8; // eax
  _BYTE *v9; // esi
  _BYTE *v10; // ebx
  unsigned int v11; // esi
  _BYTE *v12; // esi
  _BYTE *v13; // ebx
  unsigned int v14; // eax
  _BYTE *v16; // [esp+Ch] [ebp-4h]
  unsigned int v17; // [esp+18h] [ebp+8h]

  v4 = *(_DWORD *)(a1 + 4);
  v5 = *(_BYTE **)a1;
  v6 = a1 + 248;
  v16 = *(_BYTE **)a1;
  v7 = *(_BYTE **)a1;
  v17 = a1 + 248;
  if ( v4 >= a3 )
  {
    *v5 = a3;
    if ( (unsigned int)&v5[a3] >= v6 )
    {
      *(_DWORD *)(a1 + 4) = 0;
      *(_DWORD *)a1 = a1 + 8;
    }
    else
    {
      *(_DWORD *)a1 += a3;
      *(_DWORD *)(a1 + 4) -= a3;
    }
    v8 = v5 + 8;
    return 16 * (_DWORD)v8 - 15 * a1;
  }
  v9 = &v5[v4];
  if ( *v9 )
    v7 = v9;
  if ( (unsigned int)&v7[a3] >= v6 )
  {
LABEL_20:
    v12 = (_BYTE *)(a1 + 8);
    while ( v12 < v5 && (unsigned int)&v12[a3] < v17 )
    {
      if ( *v12 )
      {
        v12 += (unsigned __int8)*v12;
      }
      else
      {
        v13 = v12 + 1;
        v14 = 1;
        while ( !*v13 )
        {
          ++v13;
          ++v14;
        }
        if ( v14 >= a3 )
        {
          if ( (unsigned int)&v12[a3] >= v17 )
          {
            *(_DWORD *)(a1 + 4) = 0;
            *(_DWORD *)a1 = a1 + 8;
          }
          else
          {
            *(_DWORD *)a1 = &v12[a3];
            *(_DWORD *)(a1 + 4) = v14 - a3;
          }
          *v12 = a3;
          v8 = v12 + 8;
          return 16 * (_DWORD)v8 - 15 * a1;
        }
        a2 -= v14;
        if ( a2 < a3 )
          return 0;
        v12 = v13;
      }
    }
    return 0;
  }
  while ( *v7 )
  {
    v7 += (unsigned __int8)*v7;
LABEL_19:
    if ( (unsigned int)&v7[a3] >= v17 )
      goto LABEL_20;
  }
  v10 = v7 + 1;
  v11 = 1;
  while ( !*v10 )
  {
    ++v10;
    ++v11;
  }
  if ( v11 < a3 )
  {
    if ( v7 == v16 )
    {
      *(_DWORD *)(a1 + 4) = v11;
    }
    else
    {
      a2 -= v11;
      if ( a2 < a3 )
        return 0;
    }
    v5 = v16;
    v7 = v10;
    goto LABEL_19;
  }
  if ( (unsigned int)&v7[a3] >= v17 )
  {
    *(_DWORD *)(a1 + 4) = 0;
    *(_DWORD *)a1 = a1 + 8;
  }
  else
  {
    *(_DWORD *)a1 = &v7[a3];
    *(_DWORD *)(a1 + 4) = v11 - a3;
  }
  *v7 = a3;
  v8 = v7 + 8;
  return 16 * (_DWORD)v8 - 15 * a1;
}

/* ===== sub_6201BE10 ===== */
/* 6201BE10..6201BEB9  169 B */
int __cdecl sub_6201BE10(int a1, _DWORD *a2, _BYTE *a3, unsigned int a4)
{
  unsigned int v4; // ecx
  _DWORD *v5; // edi
  _BYTE *v6; // esi
  _BYTE *i; // eax
  bool v8; // zf
  int v9; // eax
  int v11; // [esp+Ch] [ebp-4h]

  v4 = (unsigned __int8)*a3;
  v11 = 0;
  v5 = (_DWORD *)(a1 + 8 * (((int)a2 - *(_DWORD *)(a1 + 16)) >> 12) + 24);
  if ( v4 > a4 )
  {
    *a3 = a4;
    *v5 += v4 - a4;
    v5[1] = 241;
    return 1;
  }
  if ( v4 < a4 )
  {
    v6 = &a3[a4];
    if ( a2 + 62 >= (_DWORD *)&a3[a4] )
    {
      for ( i = &a3[v4]; ; ++i )
      {
        v8 = i == v6;
        if ( i >= v6 )
          break;
        if ( *i )
        {
          v8 = i == v6;
          break;
        }
      }
      if ( v8 )
      {
        *a3 = a4;
        if ( (unsigned int)a3 <= *a2 && (unsigned int)v6 > *a2 )
        {
          if ( v6 >= (_BYTE *)a2 + 248 )
          {
            a2[1] = 0;
            *a2 = a2 + 2;
          }
          else
          {
            v9 = 0;
            *a2 = v6;
            if ( !*v6 )
            {
              do
                ++v9;
              while ( !v6[v9] );
            }
            a2[1] = v9;
          }
        }
        *v5 += v4 - a4;
        return 1;
      }
    }
  }
  return v11;
}

/* ===== __XcptFilter ===== */
/* 6201C017..6201C155  318 B */
LONG __cdecl _XcptFilter(int a1, struct _EXCEPTION_POINTERS *ExceptionInfo)
{
  _DWORD *v2; // esi
  int *v3; // eax
  void (__cdecl *v4)(int); // ebx
  int v6; // ecx
  int v7; // edx
  int v8; // ecx
  int v9; // eax
  int v10; // edi
  int v11; // [esp+8h] [ebp-4h]

  v2 = _getptd();
  v3 = (int *)xcptlookup(a1, v2[20]);
  if ( !v3 )
    return UnhandledExceptionFilter(ExceptionInfo);
  v4 = (void (__cdecl *)(int))v3[2];
  if ( !v4 )
    return UnhandledExceptionFilter(ExceptionInfo);
  if ( v4 == (void (__cdecl *)(int))5 )
  {
    v3[2] = 0;
    return 1;
  }
  else
  {
    if ( v4 != (void (__cdecl *)(int))1 )
    {
      v11 = v2[21];
      v2[21] = ExceptionInfo;
      v6 = v3[1];
      if ( v6 == 8 )
      {
        v7 = dword_6202F718;
        if ( dword_6202F718 < dword_6202F718 + dword_6202F71C )
        {
          v8 = 12 * dword_6202F718;
          do
          {
            v8 += 12;
            *(_DWORD *)(v8 + v2[20] - 4) = 0;
            ++v7;
          }
          while ( v7 < dword_6202F718 + dword_6202F71C );
        }
        v9 = *v3;
        v10 = v2[22];
        switch ( v9 )
        {
          case -1073741682:
            v2[22] = 131;
            break;
          case -1073741680:
            v2[22] = 129;
            break;
          case -1073741679:
            v2[22] = 132;
            break;
          case -1073741677:
            v2[22] = 133;
            break;
          case -1073741683:
            v2[22] = 130;
            break;
          case -1073741681:
            v2[22] = 134;
            break;
          case -1073741678:
            v2[22] = 138;
            break;
        }
        v4(8);
        v2[22] = v10;
      }
      else
      {
        v3[2] = 0;
        v4(v6);
      }
      v2[21] = v11;
    }
    return -1;
  }
}

/* ===== _xcptlookup ===== */
/* 6201C155..6201C18F  58 B */
_DWORD *__cdecl xcptlookup(int a1, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a2;
  if ( *a2 != a1 )
  {
    do
      result += 3;
    while ( result < &a2[3 * dword_6202F724] && *result != a1 );
  }
  if ( result >= &a2[3 * dword_6202F724] || *result != a1 )
    return 0;
  return result;
}

/* ===== __setdefaultprecision ===== */
/* 6201C18F..6201C1A1  18 B */
unsigned int _setdefaultprecision()
{
  return _controlfp(0x10000u, 0x30000u);
}

/* ===== __ms_p5_test_fdiv ===== */
/* 6201C1A1..6201C1DF  62 B */
BOOL _ms_p5_test_fdiv()
{
  return 4195835.0 - 4195835.0 / 3145727.0 * 3145727.0 > 1.0;
}

/* ===== __ms_p5_mp_test_fdiv ===== */
/* 6201C1DF..6201C208  41 B */
int _ms_p5_mp_test_fdiv()
{
  HMODULE ModuleHandleA; // eax
  FARPROC ProcAddress; // eax

  ModuleHandleA = GetModuleHandleA("KERNEL32");
  if ( ModuleHandleA && (ProcAddress = GetProcAddress(ModuleHandleA, "IsProcessorFeaturePresent")) != 0 )
    return ((int (__stdcall *)(_DWORD))ProcAddress)(0);
  else
    return _ms_p5_test_fdiv();
}

/* ===== __forcdecpt ===== */
/* 6201C208..6201C262  90 B */
char __cdecl _forcdecpt(char *a1)
{
  char *v1; // esi
  int v2; // eax
  char result; // al
  char *v4; // esi
  char v5; // cl

  v1 = a1;
  if ( tolower(*a1) != 101 )
  {
    do
    {
      ++v1;
      if ( cbMultiByte <= 1 )
        v2 = *((_BYTE *)off_6202D294 + 2 * *v1) & 4;
      else
        v2 = _isctype(*v1, 4);
    }
    while ( v2 );
  }
  result = *v1;
  *v1 = byte_6202D4A4;
  v4 = v1 + 1;
  do
  {
    v5 = *v4;
    *v4 = result;
    result = v5;
  }
  while ( *v4++ );
  return result;
}

/* ===== __fassign ===== */
/* 6201C2C8..6201C306  62 B */
_DWORD *__cdecl _fassign(int a1, _DWORD *a2, int a3)
{
  _DWORD *result; // eax
  _DWORD v4[2]; // [esp+0h] [ebp-8h] BYREF

  if ( a1 )
  {
    sub_6201F803(v4, a3);
    result = a2;
    *a2 = v4[0];
    a2[1] = v4[1];
  }
  else
  {
    sub_6201F85E(&a3, a3);
    result = a2;
    *a2 = a3;
  }
  return result;
}

/* ===== __cftoe ===== */
/* 6201C306..6201C367  97 B */
int __cdecl _cftoe(double *a1, int a2, int a3, int a4)
{
  double v6; // [esp+0h] [ebp-3Ch]
  char Destination[24]; // [esp+14h] [ebp-28h] BYREF
  int v8[4]; // [esp+2Ch] [ebp-10h] BYREF

  v6 = *a1;
  _fltout2(SLOBYTE(v6), SHIDWORD(v6), (int)v8, Destination);
  _fptostr((void *)((v8[0] == 45) + a2 + (a3 > 0)), a3 + 1, (int)v8);
  _cftoe2(a2, a3, a4, v8, 0);
  return a2;
}

/* ===== __cftoe2 ===== */
/* 6201C367..6201C429  194 B */
_BYTE *__cdecl _cftoe2(_BYTE *a1, int a2, int a3, int a4, char a5)
{
  _BYTE *v5; // eax
  char *v6; // eax
  int v7; // ebx

  if ( a5 )
    _shift(&a1[*(_DWORD *)a4 == 45], a2 > 0);
  v5 = a1;
  if ( *(_DWORD *)a4 == 45 )
  {
    *a1 = 45;
    v5 = a1 + 1;
  }
  if ( a2 > 0 )
  {
    *v5 = v5[1];
    *++v5 = byte_6202D4A4;
  }
  v6 = strcpy(&v5[(a5 == 0) + a2], "e+000");
  if ( a3 )
    *v6 = 69;
  if ( **(_BYTE **)(a4 + 12) != 48 )
  {
    v7 = *(_DWORD *)(a4 + 4) - 1;
    if ( v7 < 0 )
    {
      v7 = 1 - *(_DWORD *)(a4 + 4);
      v6[1] = 45;
    }
    if ( v7 >= 100 )
    {
      v6[2] += v7 / 100;
      v7 %= 100;
    }
    if ( v7 >= 10 )
    {
      v6[3] += v7 / 10;
      v7 %= 10;
    }
    v6[4] += v7;
  }
  return a1;
}

/* ===== __cftof ===== */
/* 6201C429..6201C47E  85 B */
char *__cdecl _cftof(double *a1, char *Src, size_t Size)
{
  double v5; // [esp+0h] [ebp-3Ch]
  char Destination[24]; // [esp+14h] [ebp-28h] BYREF
  int v7[4]; // [esp+2Ch] [ebp-10h] BYREF

  v5 = *a1;
  _fltout2(SLOBYTE(v5), SHIDWORD(v5), (int)v7, Destination);
  _fptostr(&Src[v7[0] == 45], Size + v7[1], (int)v7);
  _cftof2(Src, Size, (int)v7, 0);
  return Src;
}

/* ===== __cftof2 ===== */
/* 6201C47E..6201C525  167 B */
char *__cdecl _cftof2(char *Src, int Size, _DWORD *a3, char a4)
{
  int v4; // eax
  char *v5; // eax
  _BYTE *v6; // edi
  int v7; // eax
  _BYTE *v8; // edi
  int v9; // esi
  void *v10; // edi
  int v11; // esi

  v4 = a3[1] - 1;
  if ( a4 && v4 == Size )
  {
    v5 = &Src[v4 + (*a3 == 45)];
    *v5 = 48;
    v5[1] = 0;
  }
  v6 = Src;
  if ( *a3 == 45 )
  {
    *Src = 45;
    v6 = Src + 1;
  }
  v7 = a3[1];
  if ( v7 > 0 )
  {
    v8 = &v6[v7];
  }
  else
  {
    _shift(v6, 1);
    *v6 = 48;
    v8 = v6 + 1;
  }
  if ( Size > 0 )
  {
    _shift(v8, 1);
    *v8 = byte_6202D4A4;
    v9 = a3[1];
    v10 = v8 + 1;
    if ( v9 < 0 )
    {
      if ( a4 )
      {
        v11 = -v9;
      }
      else
      {
        v11 = -v9;
        if ( Size < v11 )
        {
LABEL_15:
          _shift(v10, Size);
          memset(v10, 48, Size);
          return Src;
        }
      }
      Size = v11;
      goto LABEL_15;
    }
  }
  return Src;
}

/* ===== __cftog ===== */
/* 6201C525..6201C5B8  147 B */
char *__cdecl _cftog(double *a1, char *Src, signed int Size, int a4)
{
  int v5; // esi
  char *v6; // edi
  double v8; // [esp+0h] [ebp-44h]
  char Destination[24]; // [esp+1Ch] [ebp-28h] BYREF
  int v10; // [esp+34h] [ebp-10h] BYREF
  int v11; // [esp+38h] [ebp-Ch]

  v8 = *a1;
  _fltout2(SLOBYTE(v8), SHIDWORD(v8), (int)&v10, Destination);
  v5 = v11 - 1;
  v6 = &Src[v10 == 45];
  _fptostr(v6, Size, (int)&v10);
  if ( v11 - 1 < -4 || v11 - 1 >= Size )
    return _cftoe2(Src, Size, a4, (int)&v10, 1);
  if ( v5 < v11 - 1 )
    v6[strlen(v6) - 1] = 0;
  return _cftof2(Src, Size, &v10, 1);
}

/* ===== __cfltcvt ===== */
/* 6201C5B8..6201C609  81 B */
char *__cdecl _cfltcvt(double *a1, char *Src, int a3, size_t Size, int a5)
{
  if ( a3 == 101 || a3 == 69 )
    return (char *)_cftoe(a1, (int)Src, Size, a5);
  if ( a3 == 102 )
    return _cftof(a1, Src, Size);
  return _cftog(a1, Src, Size, a5);
}

/* ===== __shift ===== */
/* 6201C609..6201C62E  37 B */
void __cdecl _shift(const char *Src, int a2)
{
  size_t v2; // eax

  if ( a2 )
  {
    v2 = strlen(Src);
    memcpy((void *)&Src[a2], Src, v2 + 1);
  }
}

/* ===== ?_set_new_handler@@YAP6AHI@ZP6AHI@Z@Z ===== */
/* 6201C62E..6201C652  36 B */
int (__cdecl *__cdecl _set_new_handler(int (__cdecl *a1)(unsigned int)))(unsigned int)
{
  int v1; // esi

  _lock(9);
  v1 = dword_62030854;
  dword_62030854 = (int)a1;
  _unlock(9);
  return (int (__cdecl *)(unsigned int))v1;
}

/* ===== sub_6201C652 ===== */
/* 6201C652..6201C658  6 B */
int sub_6201C652()
{
  return dword_62030854;
}

/* ===== __callnewh ===== */
/* 6201C658..6201C673  27 B */
int __cdecl _callnewh(size_t Size)
{
  return dword_62030854 && dword_62030854(Size);
}

/* ===== __ioinit ===== */
/* 6201C673..6201C82F  444 B */
UINT _ioinit()
{
  char *v0; // eax
  char *v1; // esi
  unsigned int i; // eax
  int v3; // edi
  LPBYTE v4; // ebx
  int *v5; // esi
  char *v6; // eax
  unsigned int j; // ecx
  int k; // esi
  int v9; // eax
  int m; // ebx
  int v11; // esi
  DWORD v12; // eax
  HANDLE StdHandle; // eax
  HANDLE v14; // edi
  DWORD FileType; // eax
  _STARTUPINFOA StartupInfo; // [esp+Ch] [ebp-48h] BYREF
  HANDLE *v18; // [esp+50h] [ebp-4h]

  v0 = (char *)malloc(0x480u);
  v1 = v0;
  if ( !v0 )
    _amsg_exit(0x1Bu);
  dword_62030B20[0] = (int)v0;
  uNumber = 32;
  for ( i = (unsigned int)(v0 + 1152); (unsigned int)v1 < i; i = dword_62030B20[0] + 1152 )
  {
    v1[4] = 0;
    *(_DWORD *)v1 = -1;
    *((_DWORD *)v1 + 2) = 0;
    v1[5] = 10;
    v1 += 36;
  }
  GetStartupInfoA(&StartupInfo);
  if ( StartupInfo.cbReserved2 && StartupInfo.lpReserved2 )
  {
    v3 = *(_DWORD *)StartupInfo.lpReserved2;
    v4 = StartupInfo.lpReserved2 + 4;
    v18 = (HANDLE *)&StartupInfo.lpReserved2[*(_DWORD *)StartupInfo.lpReserved2 + 4];
    if ( v3 >= 2048 )
      v3 = 2048;
    if ( (int)uNumber < v3 )
    {
      v5 = dword_62030B24;
      while ( 1 )
      {
        v6 = (char *)malloc(0x480u);
        if ( !v6 )
          break;
        uNumber += 32;
        *v5 = (int)v6;
        for ( j = (unsigned int)(v6 + 1152); (unsigned int)v6 < j; j = *v5 + 1152 )
        {
          v6[4] = 0;
          *(_DWORD *)v6 = -1;
          *((_DWORD *)v6 + 2) = 0;
          v6[5] = 10;
          v6 += 36;
        }
        ++v5;
        if ( (int)uNumber >= v3 )
          goto LABEL_19;
      }
      v3 = uNumber;
    }
LABEL_19:
    for ( k = 0; k < v3; ++v4 )
    {
      if ( *v18 != (HANDLE)-1 && (*v4 & 1) != 0 && ((*v4 & 8) != 0 || GetFileType(*v18)) )
      {
        v9 = dword_62030B20[k >> 5] + 36 * (k & 0x1F);
        *(_DWORD *)v9 = *v18;
        *(_BYTE *)(v9 + 4) = *v4;
      }
      ++v18;
      ++k;
    }
  }
  for ( m = 0; m < 3; ++m )
  {
    v11 = dword_62030B20[0] + 36 * m;
    if ( *(_DWORD *)v11 == -1 )
    {
      *(_BYTE *)(v11 + 4) = -127;
      if ( m )
        v12 = -(m != 1) - 11;
      else
        v12 = -10;
      StdHandle = GetStdHandle(v12);
      v14 = StdHandle;
      if ( StdHandle == (HANDLE)-1
        || (FileType = GetFileType(StdHandle)) == 0
        || (*(_DWORD *)v11 = v14, (unsigned __int8)FileType == 2) )
      {
        *(_BYTE *)(v11 + 4) |= 0x40u;
      }
      else if ( (unsigned __int8)FileType == 3 )
      {
        *(_BYTE *)(v11 + 4) |= 8u;
      }
    }
    else
    {
      *(_BYTE *)(v11 + 4) |= 0x80u;
    }
  }
  return SetHandleCount(uNumber);
}

/* ===== __ioterm ===== */
/* 6201C82F..6201C883  84 B */
void _ioterm()
{
  LPVOID *v0; // esi
  char *v1; // edi
  struct _RTL_CRITICAL_SECTION *v2; // ebx

  v0 = (LPVOID *)dword_62030B20;
  do
  {
    if ( *v0 )
    {
      v1 = (char *)*v0;
      if ( *v0 < (char *)*v0 + 1152 )
      {
        v2 = (struct _RTL_CRITICAL_SECTION *)(v1 + 12);
        do
        {
          if ( v2[-1].SpinCount )
            DeleteCriticalSection(v2);
          v1 += 36;
          v2 = (struct _RTL_CRITICAL_SECTION *)((char *)v2 + 36);
        }
        while ( v1 < (char *)*v0 + 1152 );
      }
      sub_62017455(*v0);
      *v0 = 0;
    }
    ++v0;
  }
  while ( (int)v0 < (int)&uNumber );
}

/* ===== __lseek ===== */
/* 6201C883..6201C8E8  101 B */
int __cdecl _lseek(int FileHandle, int Offset, int Origin)
{
  int v3; // edi

  if ( FileHandle < uNumber && (*(_BYTE *)(dword_62030B20[FileHandle >> 5] + 36 * (FileHandle & 0x1F) + 4) & 1) != 0 )
  {
    _lock_fhandle(FileHandle);
    v3 = _lseek_lk(FileHandle, Offset, Origin);
    _unlock_fhandle(FileHandle);
    return v3;
  }
  else
  {
    *_errno() = 9;
    *__doserrno() = 0;
    return -1;
  }
}

/* ===== __lseek_lk ===== */
/* 6201C8E8..6201C95B  115 B */
DWORD __cdecl _lseek_lk(int FileHandle, LONG lDistanceToMove, DWORD dwMoveMethod)
{
  void *osfhandle; // eax
  DWORD v4; // edi
  DWORD LastError; // eax

  osfhandle = (void *)_get_osfhandle(FileHandle);
  if ( osfhandle == (void *)-1 )
  {
    *_errno() = 9;
    return -1;
  }
  v4 = SetFilePointer(osfhandle, lDistanceToMove, 0, dwMoveMethod);
  if ( v4 == -1 )
    LastError = GetLastError();
  else
    LastError = 0;
  if ( LastError )
  {
    _dosmaperr(LastError);
    return -1;
  }
  *(_BYTE *)(dword_62030B20[FileHandle >> 5] + 36 * (FileHandle & 0x1F) + 4) &= ~2u;
  return v4;
}

/* ===== __getstream ===== */
/* 6201C95B..6201CA23  200 B */
_DWORD *_getstream()
{
  _DWORD *v0; // edi
  int v1; // esi
  int v2; // eax
  int v3; // esi
  int v4; // eax

  v0 = 0;
  _lock(2);
  v1 = 0;
  if ( dword_62031E80 > 0 )
  {
    while ( 1 )
    {
      v2 = *(_DWORD *)(dword_62030E70 + 4 * v1);
      if ( !v2 )
        break;
      if ( (*(_BYTE *)(v2 + 12) & 0x83) == 0 )
      {
        _lock_file2(v1, *(_DWORD *)(dword_62030E70 + 4 * v1));
        if ( (*(_BYTE *)(*(_DWORD *)(dword_62030E70 + 4 * v1) + 12) & 0x83) == 0 )
        {
          v0 = *(_DWORD **)(dword_62030E70 + 4 * v1);
          goto LABEL_11;
        }
        _unlock_file2(v1, *(_DWORD *)(dword_62030E70 + 4 * v1));
      }
      if ( ++v1 >= dword_62031E80 )
        goto LABEL_13;
    }
    v3 = 4 * v1;
    *(_DWORD *)(v3 + dword_62030E70) = malloc(0x38u);
    v4 = *(_DWORD *)(v3 + dword_62030E70);
    if ( !v4 )
      goto LABEL_13;
    InitializeCriticalSection((LPCRITICAL_SECTION)(v4 + 32));
    EnterCriticalSection((LPCRITICAL_SECTION)(*(_DWORD *)(v3 + dword_62030E70) + 32));
    v0 = *(_DWORD **)(v3 + dword_62030E70);
LABEL_11:
    if ( v0 )
    {
      v0[4] = -1;
      v0[1] = 0;
      v0[3] = 0;
      v0[2] = 0;
      *v0 = 0;
      v0[7] = 0;
    }
  }
LABEL_13:
  _unlock(2);
  return v0;
}

/* ===== __openfile ===== */
/* 6201CA23..6201CB93  368 B */
_DWORD *__cdecl _openfile(char *FileName, _BYTE *a2, int ShareFlag, _DWORD *a4)
{
  _BYTE *v4; // edi
  char v5; // al
  unsigned int v6; // ecx
  unsigned int v7; // esi
  int v8; // edx
  char v9; // al
  int v10; // eax
  int v11; // eax
  int v12; // eax
  int v13; // eax
  int v14; // eax
  int v15; // eax
  int v16; // ecx
  _DWORD *result; // eax
  int v18; // [esp+Ch] [ebp-8h]
  int v19; // [esp+10h] [ebp-4h]

  v4 = a2;
  v18 = 0;
  v19 = 0;
  v5 = *a2;
  if ( *a2 == 97 )
  {
    v6 = 265;
LABEL_7:
    v7 = dword_62030858 | 2;
    goto LABEL_8;
  }
  if ( v5 != 114 )
  {
    if ( v5 != 119 )
      return 0;
    v6 = 769;
    goto LABEL_7;
  }
  v6 = 0;
  v7 = dword_62030858 | 1;
LABEL_8:
  v8 = 1;
  while ( 1 )
  {
    v9 = *++v4;
    if ( !v9 || !v8 )
      break;
    if ( v9 > 84 )
    {
      v13 = v9 - 98;
      if ( v13 )
      {
        v14 = v13 - 1;
        if ( v14 )
        {
          v15 = v14 - 11;
          if ( v15 )
          {
            if ( v15 != 6 || (v6 & 0xC000) != 0 )
LABEL_38:
              v8 = 0;
            else
              BYTE1(v6) |= 0x40u;
          }
          else
          {
            if ( v18 )
              goto LABEL_38;
            v18 = 1;
            v7 &= ~0x4000u;
          }
        }
        else
        {
          if ( v18 )
            goto LABEL_38;
          v18 = 1;
          v7 |= 0x4000u;
        }
      }
      else
      {
        if ( (v6 & 0xC000) != 0 )
          goto LABEL_38;
        BYTE1(v6) |= 0x80u;
      }
    }
    else if ( v9 == 84 )
    {
      if ( (v6 & 0x1000) != 0 )
        goto LABEL_38;
      v6 |= 0x1000u;
    }
    else
    {
      v10 = v9 - 43;
      if ( v10 )
      {
        v11 = v10 - 25;
        if ( v11 )
        {
          v12 = v11 - 14;
          if ( v12 )
          {
            if ( v12 != 1 || v19 )
              goto LABEL_38;
            v19 = 1;
            v6 |= 0x20u;
          }
          else
          {
            if ( v19 )
              goto LABEL_38;
            v19 = 1;
            v6 |= 0x10u;
          }
        }
        else
        {
          if ( (v6 & 0x40) != 0 )
            goto LABEL_38;
          v6 |= 0x40u;
        }
      }
      else
      {
        if ( (v6 & 2) != 0 )
          goto LABEL_38;
        v6 = v6 & 0xFFFFFFFC | 2;
        v7 = v7 & 0xFFFFFF7C | 0x80;
      }
    }
  }
  v16 = _sopen(FileName, v6, ShareFlag, 420);
  if ( v16 < 0 )
    return 0;
  result = a4;
  ++dword_620307D0;
  a4[3] = v7;
  a4[1] = 0;
  *a4 = 0;
  a4[2] = 0;
  a4[7] = 0;
  a4[4] = v16;
  return result;
}

/* ===== __flsbuf ===== */
/* 6201CB93..6201CCAB  280 B */
int __cdecl _flsbuf(int Ch, FILE *File)
{
  FILE *v2; // esi
  int flag; // eax
  int v4; // ebx
  int v5; // eax
  char *base; // eax
  signed int v7; // edi
  int *v8; // eax

  v2 = File;
  flag = File->_flag;
  v4 = File->_file;
  if ( (flag & 0x82) == 0 || (flag & 0x40) != 0 )
    goto LABEL_24;
  if ( (flag & 1) == 0 )
    goto LABEL_6;
  File->_cnt = 0;
  if ( (flag & 0x10) == 0 )
  {
LABEL_24:
    LOBYTE(flag) = flag | 0x20;
    v2->_flag = flag;
    return -1;
  }
  LOBYTE(flag) = flag & 0xFE;
  v2->_ptr = v2->_base;
  v2->_flag = flag;
LABEL_6:
  v5 = v2->_flag;
  v2->_cnt = 0;
  File = 0;
  LOBYTE(v5) = v5 & 0xED | 2;
  v2->_flag = v5;
  if ( (v5 & 0x10C) == 0 && (v2 != &::File && v2 != &Stream || !_isatty(v4)) )
    _getbuf(v2);
  if ( (v2->_flag & 0x108) != 0 )
  {
    base = v2->_base;
    v7 = v2->_ptr - base;
    v2->_ptr = base + 1;
    v2->_cnt = v2->_bufsiz - 1;
    if ( v7 <= 0 )
    {
      if ( v4 == -1 )
        v8 = dword_6202F740;
      else
        v8 = (int *)(dword_62030B20[v4 >> 5] + 36 * (v4 & 0x1F));
      if ( (v8[1] & 0x20) != 0 )
        _lseek(v4, 0, 2);
    }
    else
    {
      File = (FILE *)_write(v4, base, v7);
    }
    *v2->_base = Ch;
  }
  else
  {
    v7 = 1;
    File = (FILE *)_write(v4, &Ch, 1u);
  }
  if ( File == (FILE *)v7 )
    return (unsigned __int8)Ch;
  v2->_flag |= 0x20u;
  return -1;
}

/* ===== __output ===== */
/* 6201CCAB..6201D3CC  1825 B */
int __cdecl _output(FILE *File, char *a2, int a3)
{
  int v3; // esi
  char v4; // bl
  char *v5; // edi
  bool v6; // zf
  int v7; // ecx
  int v8; // eax
  int int_arg; // eax
  int v10; // eax
  int v11; // esi
  int v12; // eax
  char *v13; // ecx
  char *i; // eax
  int v15; // edx
  wchar_t short_arg; // ax
  __int16 *v17; // eax
  int v18; // ecx
  unsigned int v19; // eax
  int v20; // eax
  char *j; // eax
  int v22; // edx
  _WORD *v23; // eax
  __int64 v24; // rax
  unsigned __int64 v25; // rdi
  int v26; // eax
  int v27; // ebx
  unsigned __int64 v28; // kr08_8
  _BYTE *v29; // eax
  char *v30; // eax
  char v31; // bl
  int v32; // esi
  wchar_t *v33; // ebx
  int v34; // edi
  wchar_t v35; // ax
  int v36; // eax
  char MbCh; // [esp+Ch] [ebp-248h] BYREF
  char v40; // [esp+20Bh] [ebp-49h] BYREF
  int v41; // [esp+20Ch] [ebp-48h]
  int v42; // [esp+210h] [ebp-44h]
  __int64 v43; // [esp+214h] [ebp-40h]
  char v44[4]; // [esp+21Ch] [ebp-38h] BYREF
  int v45; // [esp+220h] [ebp-34h]
  int v46; // [esp+224h] [ebp-30h]
  int v47; // [esp+228h] [ebp-2Ch]
  int v48; // [esp+22Ch] [ebp-28h]
  int v49; // [esp+230h] [ebp-24h]
  int v50; // [esp+234h] [ebp-20h]
  int v51; // [esp+238h] [ebp-1Ch]
  _WORD v52[3]; // [esp+23Eh] [ebp-16h] BYREF
  int v53; // [esp+244h] [ebp-10h]
  int v54; // [esp+248h] [ebp-Ch]
  int p_MbCh; // [esp+24Ch] [ebp-8h]
  int v56; // [esp+250h] [ebp-4h]
  char *v57; // [esp+260h] [ebp+Ch]

  v3 = 0;
  v4 = *a2;
  v5 = a2 + 1;
  v6 = *a2 == 0;
  v54 = 0;
  *(_DWORD *)&v52[1] = 0;
  v57 = a2 + 1;
  if ( !v6 )
  {
    v7 = v53;
    while ( 1 )
    {
      if ( *(int *)&v52[1] < 0 )
        return *(_DWORD *)&v52[1];
      if ( v4 < 32 || v4 > 120 )
        v8 = 0;
      else
        v8 = ProcName[v4 + 16] & 0xF;
      v46 = byte_620276F0[8 * v8 + v3] >> 4;
      switch ( v46 )
      {
        case 0:
          goto $NORMAL_STATE$1535;
        case 1:
          v53 = -1;
          v45 = 0;
          v48 = 0;
          v50 = 0;
          v51 = 0;
          v56 = 0;
          v49 = 0;
          goto LABEL_171;
        case 2:
          switch ( v4 )
          {
            case ' ':
              v56 |= 2u;
              break;
            case '#':
              LOBYTE(v56) = v56 | 0x80;
              break;
            case '+':
              v56 |= 1u;
              break;
            case '-':
              v56 |= 4u;
              break;
            case '0':
              v56 |= 8u;
              break;
          }
          goto LABEL_171;
        case 3:
          if ( v4 == 42 )
          {
            int_arg = get_int_arg(&a3);
            v50 = int_arg;
            if ( int_arg >= 0 )
              goto LABEL_171;
            v56 |= 4u;
            v10 = -int_arg;
          }
          else
          {
            v10 = v4 + 10 * v50 - 48;
          }
          v50 = v10;
          goto LABEL_171;
        case 4:
          v53 = 0;
          goto LABEL_171;
        case 5:
          if ( v4 == 42 )
          {
            v53 = get_int_arg(&a3);
            if ( v53 < 0 )
              v53 = -1;
          }
          else
          {
            v53 = v4 + 10 * v7 - 48;
          }
          goto LABEL_171;
        case 6:
          switch ( v4 )
          {
            case 'I':
              if ( *v5 == 54 && v5[1] == 52 )
              {
                BYTE1(v56) |= 0x80u;
                v57 = v5 + 2;
              }
              else
              {
                v46 = 0;
$NORMAL_STATE$1535:
                v49 = 0;
                if ( *((char *)off_6202D294 + 2 * (unsigned __int8)v4 + 1) < 0 )
                {
                  write_char(v4, File, (int)&v52[1]);
                  v4 = *v5;
                  v57 = v5 + 1;
                }
                write_char(v4, File, (int)&v52[1]);
              }
              break;
            case 'h':
              v56 |= 0x20u;
              break;
            case 'l':
              v56 |= 0x10u;
              break;
            case 'w':
              BYTE1(v56) |= 8u;
              break;
          }
          goto LABEL_171;
        case 7:
          if ( v4 > 103 )
          {
            switch ( v4 )
            {
              case 'i':
                goto LABEL_114;
              case 'n':
                v23 = (_WORD *)get_int_arg(&a3);
                if ( (v56 & 0x20) != 0 )
                  *v23 = v52[1];
                else
                  *(_DWORD *)v23 = *(_DWORD *)&v52[1];
                v48 = 1;
                goto LABEL_171;
              case 'o':
                v54 = 8;
                if ( (v56 & 0x80u) != 0 )
                  BYTE1(v56) |= 2u;
                break;
              default:
                switch ( v4 )
                {
                  case 'p':
                    v53 = 8;
LABEL_105:
                    v47 = 7;
                    break;
                  case 's':
                    goto LABEL_55;
                  case 'u':
                    goto LABEL_115;
                  case 'x':
                    v47 = 39;
                    break;
                  default:
                    goto LABEL_148;
                }
                v54 = 16;
                if ( (v56 & 0x80u) != 0 )
                {
                  LOBYTE(v52[0]) = 48;
                  v51 = 2;
                  HIBYTE(v52[0]) = v47 + 81;
                }
                break;
            }
LABEL_116:
            if ( (v56 & 0x8000) == 0 )
            {
              if ( (v56 & 0x20) != 0 )
              {
                if ( (v56 & 0x40) != 0 )
                  LODWORD(v24) = (__int16)get_int_arg(&a3);
                else
                  LODWORD(v24) = (unsigned __int16)get_int_arg(&a3);
              }
              else
              {
                if ( (v56 & 0x40) == 0 )
                {
                  v24 = (unsigned int)get_int_arg(&a3);
                  goto LABEL_126;
                }
                LODWORD(v24) = get_int_arg(&a3);
              }
              v24 = (int)v24;
            }
            else
            {
              LODWORD(v24) = get_int64_arg(&a3);
            }
LABEL_126:
            if ( (v56 & 0x40) != 0 && v24 < 0 )
            {
              HIDWORD(v25) = -(int)v24;
              BYTE1(v56) |= 1u;
              LODWORD(v25) = (unsigned __int64)-v24 >> 32;
            }
            else
            {
              v25 = __PAIR64__(v24, HIDWORD(v24));
            }
            if ( (v56 & 0x8000) == 0 )
              LODWORD(v25) = 0;
            if ( v53 >= 0 )
              v56 &= ~8u;
            else
              v53 = 1;
            if ( !v25 )
              v51 = 0;
            p_MbCh = (int)&v40;
            while ( 1 )
            {
              v26 = v53--;
              if ( v26 <= 0 && !v25 )
                break;
              v43 = v54;
              v27 = __PAIR64__(v25, HIDWORD(v25)) % v54 + 48;
              v28 = __PAIR64__(v25, HIDWORD(v25)) / v54;
              v25 = __PAIR64__(v28, HIDWORD(v28));
              if ( v27 > 57 )
                LOBYTE(v27) = v47 + v27;
              v29 = (_BYTE *)p_MbCh--;
              *v29 = v27;
            }
            v30 = &v40 - p_MbCh++;
            v54 = (int)v30;
            if ( (v56 & 0x200) != 0 && (*(_BYTE *)p_MbCh != 48 || !v30) )
            {
              --p_MbCh;
              v20 = (int)(v30 + 1);
              *(_BYTE *)p_MbCh = 48;
              goto LABEL_147;
            }
            goto LABEL_148;
          }
          if ( v4 >= 101 )
            goto LABEL_65;
          if ( v4 > 88 )
          {
            if ( v4 == 90 )
            {
              v17 = (__int16 *)get_int_arg(&a3);
              if ( v17 && (v18 = *((_DWORD *)v17 + 1)) != 0 )
              {
                if ( (v56 & 0x800) != 0 )
                {
                  v19 = (unsigned int)*v17 >> 1;
                  p_MbCh = v18;
                  v54 = v19;
                  v49 = 1;
                  goto LABEL_148;
                }
                v49 = 0;
                p_MbCh = v18;
                v20 = *v17;
              }
              else
              {
                p_MbCh = (int)off_6202F764;
                v20 = strlen(off_6202F764);
              }
              goto LABEL_147;
            }
            if ( v4 == 99 )
              goto LABEL_69;
            if ( v4 != 100 )
              goto LABEL_148;
LABEL_114:
            v56 |= 0x40u;
LABEL_115:
            v54 = 10;
            goto LABEL_116;
          }
          switch ( v4 )
          {
            case 'X':
              goto LABEL_105;
            case 'C':
              if ( (v56 & 0x830) == 0 )
                BYTE1(v56) |= 8u;
LABEL_69:
              if ( (v56 & 0x810) != 0 )
              {
                short_arg = get_short_arg(&a3);
                v54 = wctomb(&MbCh, short_arg);
                if ( v54 < 0 )
                  v48 = 1;
              }
              else
              {
                MbCh = get_int_arg(&a3);
                v54 = 1;
              }
              p_MbCh = (int)&MbCh;
              break;
            case 'E':
            case 'G':
              v45 = 1;
              v4 += 32;
LABEL_65:
              v56 |= 0x40u;
              p_MbCh = (int)&MbCh;
              if ( v7 >= 0 )
              {
                if ( !v7 && v4 == 103 )
                  v53 = 1;
              }
              else
              {
                v53 = 6;
              }
              a3 += 8;
              v41 = *(_DWORD *)(a3 - 8);
              v42 = *(_DWORD *)(a3 - 4);
              off_6202F728[0]();
            case 'S':
              if ( (v56 & 0x830) == 0 )
                BYTE1(v56) |= 8u;
LABEL_55:
              v11 = v53;
              if ( v53 == -1 )
                v11 = 0x7FFFFFFF;
              v12 = get_int_arg(&a3);
              v13 = (char *)v12;
              p_MbCh = v12;
              if ( (v56 & 0x810) != 0 )
              {
                if ( !v12 )
                {
                  v13 = (char *)off_6202F768;
                  p_MbCh = (int)off_6202F768;
                }
                v49 = 1;
                for ( i = v13; ; i += 2 )
                {
                  v15 = v11--;
                  if ( !v15 || !*(_WORD *)i )
                    break;
                }
                v20 = (i - v13) >> 1;
              }
              else
              {
                if ( !v12 )
                {
                  v13 = off_6202F764;
                  p_MbCh = (int)off_6202F764;
                }
                for ( j = v13; ; ++j )
                {
                  v22 = v11--;
                  if ( !v22 || !*j )
                    break;
                }
                v20 = j - v13;
              }
LABEL_147:
              v54 = v20;
              break;
          }
LABEL_148:
          if ( v48 )
            goto LABEL_171;
          v31 = v56;
          if ( (v56 & 0x40) == 0 )
            goto LABEL_157;
          if ( (v56 & 0x100) != 0 )
          {
            LOBYTE(v52[0]) = 45;
LABEL_156:
            v51 = 1;
            goto LABEL_157;
          }
          if ( (v56 & 1) != 0 )
          {
            LOBYTE(v52[0]) = 43;
            goto LABEL_156;
          }
          if ( (v56 & 2) != 0 )
          {
            LOBYTE(v52[0]) = 32;
            goto LABEL_156;
          }
LABEL_157:
          v32 = v50 - v51 - v54;
          if ( (v56 & 0xC) == 0 )
            write_multi_char(32, v50 - v51 - v54, File, (int)&v52[1]);
          write_string((int)v52, v51, File, (int)&v52[1]);
          if ( (v31 & 8) != 0 && (v31 & 4) == 0 )
            write_multi_char(48, v32, File, (int)&v52[1]);
          if ( v49 && v54 > 0 )
          {
            v33 = (wchar_t *)p_MbCh;
            v34 = v54 - 1;
            do
            {
              v35 = *v33++;
              v36 = wctomb(v44, v35);
              if ( v36 <= 0 )
                break;
              write_string((int)v44, v36, File, (int)&v52[1]);
            }
            while ( v34-- );
          }
          else
          {
            write_string(p_MbCh, v54, File, (int)&v52[1]);
          }
          if ( (v56 & 4) != 0 )
            write_multi_char(32, v32, File, (int)&v52[1]);
LABEL_171:
          v4 = *v57;
          v5 = v57 + 1;
          v6 = *v57++ == 0;
          if ( v6 )
            return *(_DWORD *)&v52[1];
          v7 = v53;
          v3 = v46;
          break;
        default:
          goto LABEL_171;
      }
    }
  }
  return *(_DWORD *)&v52[1];
}

/* ===== _write_char ===== */
/* 6201D3EC..6201D421  53 B */
_DWORD *__cdecl write_char(int a1, FILE *File, _DWORD *a3)
{
  int v4; // eax
  bool v5; // zf
  _DWORD *result; // eax

  if ( --File->_cnt < 0 )
  {
    v4 = _flsbuf(a1, File);
  }
  else
  {
    *File->_ptr++ = a1;
    v4 = (unsigned __int8)a1;
  }
  v5 = v4 == -1;
  result = a3;
  if ( v5 )
    *a3 = -1;
  else
    ++*a3;
  return result;
}

/* ===== _write_multi_char ===== */
/* 6201D421..6201D452  49 B */
_DWORD *__cdecl write_multi_char(int a1, _DWORD *a2, FILE *File, _DWORD *a4)
{
  _DWORD *result; // eax
  _DWORD *i; // edi

  result = a2;
  for ( i = (_DWORD *)((char *)a2 - 1); (int)result > 0; i = (_DWORD *)((char *)i - 1) )
  {
    result = write_char(a1, File, a4);
    if ( *a4 == -1 )
      break;
    result = i;
  }
  return result;
}

/* ===== _write_string ===== */
/* 6201D452..6201D48A  56 B */
_DWORD *__cdecl write_string(char *a1, _DWORD *a2, FILE *File, _DWORD *a4)
{
  _DWORD *result; // eax
  _DWORD *i; // ebx
  int v7; // eax

  result = a2;
  for ( i = (_DWORD *)((char *)a2 - 1); (int)result > 0; i = (_DWORD *)((char *)i - 1) )
  {
    v7 = *a1++;
    result = write_char(v7, File, a4);
    if ( *a4 == -1 )
      break;
    result = i;
  }
  return result;
}

/* ===== _get_int_arg ===== */
/* 6201D48A..6201D497  13 B */
int __cdecl get_int_arg(_DWORD *a1)
{
  *a1 += 4;
  return *(_DWORD *)(*a1 - 4);
}

/* ===== _get_int64_arg ===== */
/* 6201D497..6201D4A7  16 B */
__int64 __cdecl get_int64_arg(_DWORD *a1)
{
  *a1 += 8;
  return *(_QWORD *)(*a1 - 8);
}

/* ===== _get_short_arg ===== */
/* 6201D4A7..6201D4B5  14 B */
__int16 __cdecl get_short_arg(_DWORD *a1)
{
  *a1 += 4;
  return *(_WORD *)(*a1 - 4);
}

/* ===== __write ===== */
/* 6201D4B5..6201D51A  101 B */
int __cdecl _write(int FileHandle, const void *Buf, unsigned int MaxCharCount)
{
  int v3; // edi

  if ( FileHandle < uNumber && (*(_BYTE *)(dword_62030B20[FileHandle >> 5] + 36 * (FileHandle & 0x1F) + 4) & 1) != 0 )
  {
    _lock_fhandle(FileHandle);
    v3 = _write_lk(FileHandle, Buf, MaxCharCount);
    _unlock_fhandle(FileHandle);
    return v3;
  }
  else
  {
    *_errno() = 9;
    *__doserrno() = 0;
    return -1;
  }
}

/* ===== __write_lk ===== */
/* 6201D51A..6201D6A5  395 B */
int __cdecl _write_lk(int FileHandle, _BYTE *lpBuffer, DWORD nNumberOfBytesToWrite)
{
  int *v4; // ebx
  int v5; // esi
  int v6; // eax
  _BYTE *v7; // eax
  char *v8; // ecx
  char v9; // cl
  signed int v10; // edi
  _BYTE Buffer[1028]; // [esp+Ch] [ebp-414h] BYREF
  int v12; // [esp+410h] [ebp-10h]
  DWORD NumberOfBytesWritten; // [esp+414h] [ebp-Ch] BYREF
  DWORD v14; // [esp+418h] [ebp-8h]
  char *v15; // [esp+41Ch] [ebp-4h]
  DWORD FileHandlea; // [esp+428h] [ebp+8h]

  v14 = 0;
  v12 = 0;
  if ( !nNumberOfBytesToWrite )
    return 0;
  v4 = &dword_62030B20[FileHandle >> 5];
  v5 = 36 * (FileHandle & 0x1F);
  if ( (*(_BYTE *)(*v4 + v5 + 4) & 0x20) != 0 )
    _lseek_lk(FileHandle, 0, 2u);
  v6 = v5 + *v4;
  if ( *(char *)(v6 + 4) >= 0 )
  {
    if ( WriteFile(*(HANDLE *)v6, lpBuffer, nNumberOfBytesToWrite, &NumberOfBytesWritten, 0) )
    {
      FileHandlea = 0;
      v14 = NumberOfBytesWritten;
    }
    else
    {
      FileHandlea = GetLastError();
    }
  }
  else
  {
    v15 = lpBuffer;
    FileHandlea = 0;
    while ( 1 )
    {
      v7 = Buffer;
      do
      {
        if ( v15 - lpBuffer >= nNumberOfBytesToWrite )
          break;
        v8 = v15++;
        v9 = *v8;
        if ( v9 == 10 )
        {
          ++v12;
          *v7++ = 13;
        }
        *v7++ = v9;
      }
      while ( v7 - Buffer < 1024 );
      v10 = v7 - Buffer;
      if ( !WriteFile(*(HANDLE *)(*v4 + v5), Buffer, v7 - Buffer, &NumberOfBytesWritten, 0) )
        break;
      v14 += NumberOfBytesWritten;
      if ( (int)NumberOfBytesWritten < v10 || v15 - lpBuffer >= nNumberOfBytesToWrite )
        goto LABEL_15;
    }
    FileHandlea = GetLastError();
  }
LABEL_15:
  if ( v14 )
    return v14 - v12;
  if ( FileHandlea )
  {
    if ( FileHandlea == 5 )
    {
      *_errno() = 9;
      *__doserrno() = 5;
    }
    else
    {
      _dosmaperr(FileHandlea);
    }
  }
  else
  {
    if ( (*(_BYTE *)(*v4 + v5 + 4) & 0x40) != 0 && *lpBuffer == 26 )
      return 0;
    *_errno() = 28;
    *__doserrno() = 0;
  }
  return -1;
}

/* ===== __close ===== */
/* 6201D6A5..6201D702  93 B */
int __cdecl _close(int FileHandle)
{
  int v1; // edi

  if ( FileHandle < uNumber && (*(_BYTE *)(dword_62030B20[FileHandle >> 5] + 36 * (FileHandle & 0x1F) + 4) & 1) != 0 )
  {
    _lock_fhandle(FileHandle);
    v1 = _close_lk(FileHandle);
    _unlock_fhandle(FileHandle);
    return v1;
  }
  else
  {
    *_errno() = 9;
    *__doserrno() = 0;
    return -1;
  }
}

/* ===== __close_lk ===== */
/* 6201D702..6201D785  131 B */
int __cdecl _close_lk(int FileHandle)
{
  intptr_t osfhandle; // edi
  void *v2; // eax
  DWORD LastError; // edi

  if ( _get_osfhandle(FileHandle) == -1
    || (FileHandle == 1 || FileHandle == 2) && (osfhandle = _get_osfhandle(2), _get_osfhandle(1) == osfhandle)
    || (v2 = (void *)_get_osfhandle(FileHandle), CloseHandle(v2)) )
  {
    LastError = 0;
  }
  else
  {
    LastError = GetLastError();
  }
  _free_osfhnd(FileHandle);
  *(_BYTE *)(dword_62030B20[FileHandle >> 5] + 36 * (FileHandle & 0x1F) + 4) = 0;
  if ( !LastError )
    return 0;
  _dosmaperr(LastError);
  return -1;
}

/* ===== __freebuf ===== */
/* 6201D785..6201D7B0  43 B */
int __cdecl _freebuf(int a1)
{
  int result; // eax

  result = *(_DWORD *)(a1 + 12);
  if ( (result & 0x83) != 0 && (result & 8) != 0 )
  {
    sub_62017455(*(LPVOID *)(a1 + 8));
    *(_WORD *)(a1 + 12) &= 0xFBF7u;
    result = 0;
    *(_DWORD *)a1 = 0;
    *(_DWORD *)(a1 + 8) = 0;
    *(_DWORD *)(a1 + 4) = 0;
  }
  return result;
}

/* ===== __filbuf ===== */
/* 6201D7B0..6201D88C  220 B */
int __cdecl _filbuf(FILE *File)
{
  int flag; // eax
  int v2; // eax
  int v3; // edx
  int *v4; // edi
  int v5; // ecx
  char *ptr; // ecx
  int result; // eax

  flag = File->_flag;
  if ( (flag & 0x83) == 0 || (flag & 0x40) != 0 )
    return -1;
  if ( (flag & 2) != 0 )
  {
    LOBYTE(flag) = flag | 0x20;
    File->_flag = flag;
    return -1;
  }
  LOBYTE(flag) = flag | 1;
  File->_flag = flag;
  if ( (flag & 0x10C) != 0 )
    File->_ptr = File->_base;
  else
    _getbuf(File);
  v2 = _read(File->_file, File->_base, File->_bufsiz);
  File->_cnt = v2;
  if ( !v2 || v2 == -1 )
  {
    File->_flag |= v2 != 0 ? 32 : 16;
    File->_cnt = 0;
    return -1;
  }
  v3 = File->_flag;
  if ( (v3 & 0x82) == 0 )
  {
    v4 = File->_file == -1 ? dword_6202F740 : (int *)(dword_62030B20[File->_file >> 5] + 36 * (File->_file & 0x1F));
    if ( (v4[1] & 0x82) == 0x82 )
    {
      BYTE1(v3) |= 0x20u;
      File->_flag = v3;
    }
  }
  if ( File->_bufsiz == 512 )
  {
    v5 = File->_flag;
    if ( (v5 & 8) != 0 && (v5 & 0x400) == 0 )
      File->_bufsiz = 4096;
  }
  ptr = File->_ptr;
  File->_cnt = v2 - 1;
  result = (unsigned __int8)*ptr;
  File->_ptr = ptr + 1;
  return result;
}

/* ===== __read ===== */
/* 6201D88C..6201D8F1  101 B */
int __cdecl _read(int FileHandle, void *DstBuf, unsigned int MaxCharCount)
{
  int lk; // edi

  if ( FileHandle < uNumber && (*(_BYTE *)(dword_62030B20[FileHandle >> 5] + 36 * (FileHandle & 0x1F) + 4) & 1) != 0 )
  {
    _lock_fhandle(FileHandle);
    lk = _read_lk(FileHandle, DstBuf, MaxCharCount);
    _unlock_fhandle(FileHandle);
    return lk;
  }
  else
  {
    *_errno() = 9;
    *__doserrno() = 0;
    return -1;
  }
}

/* ===== __read_lk ===== */
/* 6201D8F1..6201DACA  473 B */
unsigned int __cdecl _read_lk(int FileHandle, char *lpBuffer, DWORD nNumberOfBytesToRead)
{
  char *v3; // ebx
  char *v4; // edx
  int *v5; // edi
  int v6; // esi
  int v7; // eax
  char v8; // cl
  char v9; // al
  int v10; // eax
  DWORD LastError; // eax
  int v13; // eax
  char *v14; // ecx
  char v15; // al
  char v16; // al
  char *v17; // ecx
  bool v18; // cf
  char v19; // al
  char v20; // al
  _BYTE *v21; // esi
  DWORD NumberOfBytesRead; // [esp+Ch] [ebp-Ch] BYREF
  unsigned int v23; // [esp+10h] [ebp-8h]
  char Buffer; // [esp+17h] [ebp-1h] BYREF
  char *nNumberOfBytesToReada; // [esp+28h] [ebp+10h]

  v23 = 0;
  v3 = lpBuffer;
  v4 = lpBuffer;
  if ( nNumberOfBytesToRead )
  {
    v5 = &dword_62030B20[FileHandle >> 5];
    v6 = 36 * (FileHandle & 0x1F);
    v7 = v6 + *v5;
    v8 = *(_BYTE *)(v7 + 4);
    if ( (v8 & 2) == 0 )
    {
      if ( (v8 & 0x48) != 0 )
      {
        v9 = *(_BYTE *)(v7 + 5);
        if ( v9 != 10 )
        {
          --nNumberOfBytesToRead;
          *lpBuffer = v9;
          v10 = *v5;
          v4 = lpBuffer + 1;
          v23 = 1;
          *(_BYTE *)(v10 + v6 + 5) = 10;
        }
      }
      if ( !ReadFile(*(HANDLE *)(*v5 + 36 * (FileHandle & 0x1F)), v4, nNumberOfBytesToRead, &NumberOfBytesRead, 0) )
      {
        LastError = GetLastError();
        if ( LastError == 5 )
        {
          *_errno() = 9;
          *__doserrno() = 5;
          return -1;
        }
        if ( LastError != 109 )
        {
          _dosmaperr(LastError);
          return -1;
        }
        return 0;
      }
      v13 = *v5;
      v23 += NumberOfBytesRead;
      v14 = (char *)(v13 + v6 + 4);
      v15 = *v14;
      if ( *v14 < 0 )
      {
        if ( NumberOfBytesRead && *lpBuffer == 10 )
          v16 = v15 | 4;
        else
          v16 = v15 & 0xFB;
        *v14 = v16;
        nNumberOfBytesToReada = lpBuffer;
        v17 = &lpBuffer[v23];
        v18 = lpBuffer < &lpBuffer[v23];
        v23 += (unsigned int)lpBuffer;
        if ( v18 )
        {
          do
          {
            v19 = *nNumberOfBytesToReada;
            if ( *nNumberOfBytesToReada == 26 )
            {
              v21 = (_BYTE *)(*v5 + v6 + 4);
              if ( (*v21 & 0x40) == 0 )
                *v21 |= 2u;
              return v3 - lpBuffer;
            }
            if ( v19 == 13 )
            {
              if ( nNumberOfBytesToReada >= v17 - 1 )
              {
                ++nNumberOfBytesToReada;
                if ( !ReadFile(*(HANDLE *)(*v5 + 36 * (FileHandle & 0x1F)), &Buffer, 1u, &NumberOfBytesRead, 0)
                  && GetLastError()
                  || !NumberOfBytesRead )
                {
LABEL_35:
                  *v3 = 13;
                  goto LABEL_36;
                }
                if ( (*(_BYTE *)(*v5 + v6 + 4) & 0x48) != 0 )
                {
                  v20 = Buffer;
                  if ( Buffer == 10 )
                    goto LABEL_33;
                  *v3++ = 13;
                  *(_BYTE *)(*v5 + v6 + 5) = v20;
                }
                else
                {
                  if ( v3 == lpBuffer && Buffer == 10 )
                    goto LABEL_33;
                  _lseek_lk(FileHandle, -1, 1u);
                  if ( Buffer != 10 )
                    goto LABEL_35;
                }
              }
              else
              {
                if ( nNumberOfBytesToReada[1] == 10 )
                {
                  nNumberOfBytesToReada += 2;
LABEL_33:
                  *v3 = 10;
LABEL_36:
                  ++v3;
                  goto LABEL_37;
                }
                *v3++ = 13;
                ++nNumberOfBytesToReada;
              }
            }
            else
            {
              *v3++ = v19;
              ++nNumberOfBytesToReada;
            }
LABEL_37:
            v17 = (char *)v23;
          }
          while ( (unsigned int)nNumberOfBytesToReada < v23 );
        }
        return v3 - lpBuffer;
      }
      return v23;
    }
  }
  return 0;
}

/* ===== __commit ===== */
/* 6201DACA..6201DB5D  147 B */
int __cdecl _commit(int FileHandle)
{
  int *v1; // edi
  int v2; // esi
  void *osfhandle; // eax
  DWORD LastError; // esi

  if ( FileHandle < uNumber )
  {
    v1 = &dword_62030B20[FileHandle >> 5];
    v2 = 36 * (FileHandle & 0x1F);
    if ( (*(_BYTE *)(*v1 + v2 + 4) & 1) != 0 )
    {
      _lock_fhandle(FileHandle);
      if ( (*(_BYTE *)(*v1 + v2 + 4) & 1) != 0 )
      {
        osfhandle = (void *)_get_osfhandle(FileHandle);
        if ( FlushFileBuffers(osfhandle) )
          LastError = 0;
        else
          LastError = GetLastError();
        if ( !LastError )
          goto LABEL_10;
        *__doserrno() = LastError;
      }
      *_errno() = 9;
      LastError = -1;
LABEL_10:
      _unlock_fhandle(FileHandle);
      return LastError;
    }
  }
  *_errno() = 9;
  return -1;
}

/* ===== __stbuf ===== */
/* 6201DB5D..6201DBEA  141 B */
int __cdecl _stbuf(int a1)
{
  int v1; // eax
  int *v2; // edi
  void *v3; // eax
  int v4; // edi

  if ( !_isatty(*(_DWORD *)(a1 + 16)) )
    return 0;
  if ( (FILE *)a1 == &File )
  {
    v1 = 0;
  }
  else
  {
    if ( (FILE *)a1 != &Stream )
      return 0;
    v1 = 1;
  }
  ++dword_620307D0;
  if ( (*(_WORD *)(a1 + 12) & 0x10C) != 0 )
    return 0;
  v2 = &dword_6203085C[v1];
  if ( *v2 || (v3 = malloc(0x1000u), (*v2 = (int)v3) != 0) )
  {
    v4 = *v2;
    *(_DWORD *)(a1 + 24) = 4096;
    *(_DWORD *)(a1 + 8) = v4;
    *(_DWORD *)a1 = v4;
    *(_DWORD *)(a1 + 4) = 4096;
  }
  else
  {
    *(_DWORD *)(a1 + 8) = a1 + 20;
    *(_DWORD *)a1 = a1 + 20;
    *(_DWORD *)(a1 + 24) = 2;
    *(_DWORD *)(a1 + 4) = 2;
  }
  *(_WORD *)(a1 + 12) |= 0x1102u;
  return 1;
}

/* ===== __ftbuf ===== */
/* 6201DBEA..6201DC14  42 B */
int __cdecl _ftbuf(int a1, int a2)
{
  int result; // eax

  if ( a1 )
  {
    if ( (*(_BYTE *)(a2 + 13) & 0x10) != 0 )
    {
      result = _flush((_DWORD *)a2);
      *(_BYTE *)(a2 + 13) &= 0xEEu;
      *(_DWORD *)(a2 + 24) = 0;
      *(_DWORD *)a2 = 0;
      *(_DWORD *)(a2 + 8) = 0;
    }
  }
  return result;
}

/* ===== __fcloseall ===== */
/* 6201DC14..6201DC95  129 B */
int __cdecl _fcloseall()
{
  int v0; // ebx
  int i; // edi
  int v2; // esi
  int v3; // eax

  v0 = 0;
  _lock(2);
  for ( i = 3; i < dword_62031E80; ++i )
  {
    v2 = 4 * i;
    v3 = *(_DWORD *)(4 * i + dword_62030E70);
    if ( v3 )
    {
      if ( (*(_BYTE *)(v3 + 12) & 0x83) != 0 && fclose(*(FILE **)(4 * i + dword_62030E70)) != -1 )
        ++v0;
      if ( i >= 20 )
      {
        DeleteCriticalSection((LPCRITICAL_SECTION)(*(_DWORD *)(v2 + dword_62030E70) + 32));
        sub_62017455(*(LPVOID *)(v2 + dword_62030E70));
        *(_DWORD *)(v2 + dword_62030E70) = 0;
      }
    }
  }
  _unlock(2);
  return v0;
}

/* ===== _memset ===== */
/* 6201DCA0..6201DCF8  88 B */
void *__cdecl memset(void *a1, int Val, size_t Size)
{
  size_t v3; // edx
  int v4; // eax
  _BYTE *v5; // edi
  int v6; // ecx
  size_t v7; // ecx
  unsigned int v8; // ecx

  v3 = Size;
  if ( !Size )
    return a1;
  LOBYTE(v4) = Val;
  v5 = a1;
  if ( Size < 4 )
    goto LABEL_13;
  v6 = -(int)a1 & 3;
  if ( v6 )
  {
    v3 = Size - v6;
    do
    {
      *v5++ = Val;
      --v6;
    }
    while ( v6 );
  }
  v4 = 16843009 * (unsigned __int8)Val;
  v7 = v3;
  v3 &= 3u;
  v8 = v7 >> 2;
  if ( !v8 || (memset32(v5, v4, v8), v5 += 4 * v8, v3) )
  {
LABEL_13:
    do
    {
      *v5++ = v4;
      --v3;
    }
    while ( v3 );
  }
  return a1;
}

/* ===== __setenvp ===== */
/* 6201DCF8..6201DDB1  185 B */
void _setenvp()
{
  char *v0; // esi
  int v1; // edi
  char **v2; // esi
  const char *i; // edi
  size_t v4; // eax
  size_t v5; // ebp
  char *v6; // eax

  if ( !dword_62031E88 )
    __initmbctable();
  v0 = dword_620307D8;
  v1 = 0;
  while ( *v0 )
  {
    if ( *v0 != 61 )
      ++v1;
    v0 += strlen(v0) + 1;
  }
  v2 = (char **)malloc(4 * v1 + 4);
  dword_620307AC = v2;
  if ( !v2 )
    _amsg_exit(9u);
  for ( i = dword_620307D8; *i; i += v5 )
  {
    v4 = strlen(i);
    v5 = v4 + 1;
    if ( *i != 61 )
    {
      v6 = (char *)malloc(v4 + 1);
      *v2 = v6;
      if ( !v6 )
        _amsg_exit(9u);
      strcpy(*v2++, i);
    }
  }
  sub_62017455(dword_620307D8);
  dword_620307D8 = 0;
  *v2 = 0;
  dword_62031E84 = 1;
}

/* ===== __setargv ===== */
/* 6201DDB1..6201DE4A  153 B */
int _setargv()
{
  CHAR *v0; // edi
  char *v1; // esi
  int result; // eax
  int v3; // [esp+Ch] [ebp-8h] BYREF
  int v4; // [esp+10h] [ebp-4h] BYREF

  if ( !dword_62031E88 )
    __initmbctable();
  GetModuleFileNameA(0, Filename, 0x104u);
  dword_620307BC = (int)Filename;
  v0 = Filename;
  if ( *(_BYTE *)dword_62030E68 )
    v0 = (CHAR *)dword_62030E68;
  parse_cmdline(v0, 0, 0, &v4, &v3);
  v1 = (char *)malloc(v3 + 4 * v4);
  if ( !v1 )
    _amsg_exit(8u);
  parse_cmdline(v0, v1, &v1[4 * v4], &v4, &v3);
  result = v4 - 1;
  dword_620307A4 = (int)v1;
  dword_620307A0 = v4 - 1;
  return result;
}

/* ===== _parse_cmdline ===== */
/* 6201DE4A..6201DFFE  436 B */
_DWORD *__cdecl parse_cmdline(unsigned __int8 *a1, unsigned __int8 **a2, unsigned __int8 *a3, _DWORD *a4, _DWORD *a5)
{
  unsigned __int8 *v6; // esi
  unsigned __int8 **v7; // edi
  unsigned __int8 *v8; // eax
  unsigned __int8 v9; // dl
  unsigned __int8 v10; // dl
  unsigned int v11; // ebx
  unsigned int v12; // edx
  unsigned int v13; // ebx
  unsigned int v14; // ebx
  unsigned __int8 v15; // dl
  _DWORD *result; // eax
  int v17; // [esp+14h] [ebp+8h]
  BOOL v18; // [esp+24h] [ebp+18h]

  *a5 = 0;
  v6 = a3;
  v7 = a2;
  *a4 = 1;
  v8 = a1;
  if ( a2 )
  {
    *a2 = a3;
    v7 = ++a2;
  }
  if ( *a1 == 34 )
  {
    while ( 1 )
    {
      v9 = *++v8;
      if ( v9 == 34 || !v9 )
        break;
      if ( (byte_62030D61[v9] & 4) != 0 )
      {
        ++*a5;
        if ( v6 )
          *v6++ = *v8++;
      }
      ++*a5;
      if ( v6 )
        *v6++ = *v8;
    }
    ++*a5;
    if ( v6 )
      *v6++ = 0;
    if ( *v8 == 34 )
      ++v8;
  }
  else
  {
    do
    {
      ++*a5;
      if ( v6 )
        *v6++ = *v8;
      v10 = *v8++;
      if ( (byte_62030D61[v10] & 4) != 0 )
      {
        ++*a5;
        if ( v6 )
          *v6++ = *v8;
        ++v8;
      }
      if ( v10 == 32 )
        break;
      if ( !v10 )
      {
        --v8;
        goto LABEL_28;
      }
    }
    while ( v10 != 9 );
    if ( v6 )
      *(v6 - 1) = 0;
  }
LABEL_28:
  v18 = 0;
  while ( *v8 )
  {
    while ( *v8 == 32 || *v8 == 9 )
      ++v8;
    if ( !*v8 )
      break;
    if ( v7 )
    {
      *v7++ = v6;
      a2 = v7;
    }
    ++*a4;
    while ( 1 )
    {
      v17 = 1;
      v11 = 0;
      while ( *v8 == 92 )
      {
        ++v8;
        ++v11;
      }
      if ( *v8 == 34 )
      {
        if ( (v11 & 1) == 0 )
        {
          if ( v18 && v8[1] == 34 )
            ++v8;
          else
            v17 = 0;
          v7 = a2;
          v18 = !v18;
        }
        v11 >>= 1;
      }
      v12 = v11;
      v13 = v11 - 1;
      if ( v12 )
      {
        v14 = v13 + 1;
        do
        {
          if ( v6 )
            *v6++ = 92;
          ++*a5;
          --v14;
        }
        while ( v14 );
      }
      v15 = *v8;
      if ( !*v8 || !v18 && (v15 == 32 || v15 == 9) )
        break;
      if ( v17 )
      {
        if ( v6 )
        {
          if ( (byte_62030D61[v15] & 4) != 0 )
          {
            *v6++ = v15;
            ++v8;
            ++*a5;
          }
          *v6++ = *v8;
        }
        else if ( (byte_62030D61[v15] & 4) != 0 )
        {
          ++v8;
          ++*a5;
        }
        ++*a5;
      }
      ++v8;
    }
    if ( v6 )
      *v6++ = 0;
    ++*a5;
  }
  if ( v7 )
    *v7 = 0;
  result = a4;
  ++*a4;
  return result;
}

/* ===== ___crtGetEnvironmentStringsA ===== */
/* 6201DFFE..6201E130  306 B */
CHAR *__crtGetEnvironmentStringsA()
{
  CHAR *v0; // ebx
  WCHAR *EnvironmentStringsW; // esi
  LPCH EnvironmentStrings; // edi
  WCHAR *i; // eax
  size_t v4; // eax
  int v5; // ebp
  CHAR *v6; // eax
  LPCH j; // eax
  size_t v9; // ebp
  void *v10; // eax
  void *v11; // esi
  CHAR *lpMem; // [esp+10h] [ebp-8h]
  int cchWideChar; // [esp+14h] [ebp-4h]

  v0 = 0;
  EnvironmentStringsW = 0;
  EnvironmentStrings = 0;
  if ( dword_62030968 )
  {
    if ( dword_62030968 == 1 )
      goto LABEL_7;
    if ( dword_62030968 != 2 )
      return 0;
  }
  else
  {
    EnvironmentStringsW = GetEnvironmentStringsW();
    if ( EnvironmentStringsW )
    {
      dword_62030968 = 1;
LABEL_7:
      if ( EnvironmentStringsW || (EnvironmentStringsW = GetEnvironmentStringsW()) != 0 )
      {
        for ( i = EnvironmentStringsW; *i; ++i )
        {
          do
            ++i;
          while ( *i );
        }
        cchWideChar = i - EnvironmentStringsW + 1;
        v4 = WideCharToMultiByte(0, 0, EnvironmentStringsW, cchWideChar, 0, 0, 0, 0);
        v5 = v4;
        if ( v4 )
        {
          v6 = (CHAR *)malloc(v4);
          lpMem = v6;
          if ( v6 )
          {
            if ( !WideCharToMultiByte(0, 0, EnvironmentStringsW, cchWideChar, v6, v5, 0, 0) )
            {
              sub_62017455(lpMem);
              lpMem = 0;
            }
            v0 = lpMem;
          }
        }
        FreeEnvironmentStringsW(EnvironmentStringsW);
        return v0;
      }
      return 0;
    }
    EnvironmentStrings = GetEnvironmentStrings();
    if ( !EnvironmentStrings )
      return 0;
    dword_62030968 = 2;
  }
  if ( !EnvironmentStrings )
  {
    EnvironmentStrings = GetEnvironmentStrings();
    if ( !EnvironmentStrings )
      return 0;
  }
  for ( j = EnvironmentStrings; *j; ++j )
  {
    do
      ++j;
    while ( *j );
  }
  v9 = j - EnvironmentStrings + 1;
  v10 = malloc(v9);
  v11 = v10;
  if ( v10 )
    memcpy_0(v10, EnvironmentStrings, v9);
  else
    v11 = 0;
  FreeEnvironmentStringsA(EnvironmentStrings);
  return (CHAR *)v11;
}

/* ===== __FF_MSGBANNER ===== */
/* 6201E130..6201E169  57 B */
int _FF_MSGBANNER()
{
  int result; // eax

  result = dword_620307E0;
  if ( dword_620307E0 == 1 || !dword_620307E0 && dword_620307E4 == 1 )
  {
    _NMSG_WRITE(0xFCu);
    if ( dword_6203096C )
      dword_6203096C();
    return _NMSG_WRITE(0xFFu);
  }
  return result;
}

/* ===== __NMSG_WRITE ===== */
/* 6201E169..6201E2BC  339 B */
int *__cdecl _NMSG_WRITE(DWORD NumberOfBytesWritten)
{
  int v1; // ecx
  int *result; // eax
  int v3; // esi
  char *v4; // edi
  const char **v5; // esi
  HANDLE StdHandle; // eax
  const char *v7; // [esp-14h] [ebp-1B8h]
  DWORD v8; // [esp-10h] [ebp-1B4h]
  DWORD *p_NumberOfBytesWritten; // [esp-Ch] [ebp-1B0h]
  int v10; // [esp-8h] [ebp-1ACh]
  CHAR Filename[260]; // [esp+0h] [ebp-1A4h] BYREF
  char Destination[160]; // [esp+104h] [ebp-A0h] BYREF
  int savedregs; // [esp+1A4h] [ebp+0h] BYREF

  v1 = 0;
  result = dword_6202F770;
  do
  {
    if ( NumberOfBytesWritten == *result )
      break;
    result += 2;
    ++v1;
  }
  while ( (int)result < (int)&dword_6202F800 );
  v3 = 2 * v1;
  if ( NumberOfBytesWritten == dword_6202F770[2 * v1] )
  {
    result = (int *)dword_620307E0;
    if ( dword_620307E0 == 1 || !dword_620307E0 && dword_620307E4 == 1 )
    {
      v5 = (const char **)&(&off_6202F774)[v3];
      v10 = 0;
      p_NumberOfBytesWritten = &NumberOfBytesWritten;
      v8 = strlen(*v5);
      v7 = *v5;
      StdHandle = GetStdHandle(0xFFFFFFF4);
      return (int *)WriteFile(StdHandle, v7, v8, &NumberOfBytesWritten, 0);
    }
    else if ( NumberOfBytesWritten != 252 )
    {
      if ( !GetModuleFileNameA(0, Filename, 0x104u) )
        strcpy(Filename, "<program name unknown>");
      v4 = Filename;
      if ( strlen(Filename) + 1 > 0x3C )
      {
        v4 = (char *)&savedregs + strlen(Filename) - 479;
        strncpy(v4, "...", 3u);
      }
      strcpy(Destination, "Runtime Error!\n\nProgram: ");
      strcat(Destination, v4);
      strcat(Destination, "\n\n");
      strcat(Destination, (&off_6202F774)[v3]);
      return (int *)__crtMessageBoxA(Destination, "Microsoft Visual C++ Runtime Library", 73744);
    }
  }
  return result;
}

/* ===== _strcpy ===== */
/* 6201E2F0..6201E2F7  7 B */
char *__cdecl strcpy(char *Destination, const char *Source)
{
  JUMPOUT(0x6201E361);
}

/* ===== _strcat ===== */
/* 6201E300..6201E3E0  224 B */
char *__cdecl strcat(char *Destination, const char *Source)
{
  char *v2; // ecx
  int v4; // eax
  int v5; // eax
  char *v6; // edi
  const char *v7; // ecx
  int v8; // edx
  int v9; // eax
  char *result; // eax

  v2 = Destination;
  if ( ((unsigned __int8)Destination & 3) == 0 )
    goto find_end_of_dest_string_loop;
  do
  {
    if ( !*v2++ )
    {
start_byte_3:
      v6 = v2 - 1;
      goto copy_start;
    }
  }
  while ( ((unsigned __int8)v2 & 3) != 0 );
  while ( 1 )
  {
    do
    {
find_end_of_dest_string_loop:
      v4 = (*(_DWORD *)v2 + 2130640639) ^ ~*(_DWORD *)v2;
      v2 += 4;
    }
    while ( (v4 & 0x81010100) == 0 );
    v5 = *((_DWORD *)v2 - 1);
    if ( !(_BYTE)v5 )
      break;
    if ( !BYTE1(v5) )
    {
      v6 = v2 - 3;
      goto copy_start;
    }
    if ( (v5 & 0xFF0000) == 0 )
    {
      v6 = v2 - 2;
      goto copy_start;
    }
    if ( (v5 & 0xFF000000) == 0 )
      goto start_byte_3;
  }
  v6 = v2 - 4;
copy_start:
  v7 = Source;
  if ( ((unsigned __int8)Source & 3) == 0 )
    goto main_loop_entrance;
  while ( 1 )
  {
    LOBYTE(v8) = *v7++;
    if ( !(_BYTE)v8 )
      break;
    *v6++ = v8;
    if ( ((unsigned __int8)v7 & 3) == 0 )
    {
      while ( 1 )
      {
main_loop_entrance:
        v9 = (*(_DWORD *)v7 + 2130640639) ^ ~*(_DWORD *)v7;
        v8 = *(_DWORD *)v7;
        v7 += 4;
        if ( (v9 & 0x81010100) != 0 )
        {
          if ( !(_BYTE)v8 )
            goto LABEL_26;
          if ( !BYTE1(v8) )
          {
            *(_WORD *)v6 = (unsigned __int8)v8;
            return Destination;
          }
          if ( (v8 & 0xFF0000) == 0 )
          {
            *(_WORD *)v6 = v8;
            result = Destination;
            v6[2] = 0;
            return result;
          }
          if ( (v8 & 0xFF000000) == 0 )
          {
            *(_DWORD *)v6 = v8;
            return Destination;
          }
        }
        *(_DWORD *)v6 = v8;
        v6 += 4;
      }
    }
  }
LABEL_26:
  *v6 = v8;
  return Destination;
}

/* ===== _strcmp ===== */
/* 6201E3E0..6201E464  132 B */
int __cdecl strcmp(const char *Str1, const char *Str2)
{
  const char *v2; // edx
  const char *v3; // ecx
  unsigned int v4; // eax
  bool v5; // cf
  unsigned int v6; // eax
  __int16 v8; // ax

  v2 = Str1;
  v3 = Str2;
  if ( ((unsigned __int8)Str1 & 3) == 0 )
  {
dodwords:
    while ( 1 )
    {
      v4 = *(_DWORD *)v2;
      v5 = (unsigned __int8)*(_DWORD *)v2 < (unsigned int)*v3;
      if ( (unsigned __int8)*(_DWORD *)v2 != *v3 )
        break;
      if ( !(_BYTE)v4 )
        return 0;
      v5 = BYTE1(v4) < (unsigned int)v3[1];
      if ( BYTE1(v4) != v3[1] )
        break;
      if ( !BYTE1(v4) )
        return 0;
      v6 = HIWORD(v4);
      v5 = (unsigned __int8)v6 < (unsigned int)v3[2];
      if ( (_BYTE)v6 != v3[2] )
        break;
      if ( !(_BYTE)v6 )
        return 0;
      v5 = BYTE1(v6) < (unsigned int)v3[3];
      if ( BYTE1(v6) != v3[3] )
        break;
      v3 += 4;
      v2 += 4;
      if ( !BYTE1(v6) )
        return 0;
    }
    return -2 * v5 + 1;
  }
  if ( ((unsigned __int8)Str1 & 1) != 0 )
  {
    v2 = Str1 + 1;
    v5 = *Str1 < (unsigned int)*Str2;
    if ( *Str1 != *Str2 )
      return -2 * v5 + 1;
    v3 = Str2 + 1;
    if ( !*Str1 )
      return 0;
    if ( ((unsigned __int8)v2 & 2) == 0 )
      goto dodwords;
  }
  v8 = *(_WORD *)v2;
  v2 += 2;
  v5 = (unsigned __int8)v8 < (unsigned int)*v3;
  if ( (_BYTE)v8 != *v3 )
    return -2 * v5 + 1;
  if ( !(_BYTE)v8 )
    return 0;
  v5 = HIBYTE(v8) < (unsigned int)v3[1];
  if ( HIBYTE(v8) == v3[1] )
  {
    if ( HIBYTE(v8) )
    {
      v3 += 2;
      goto dodwords;
    }
    return 0;
  }
  return -2 * v5 + 1;
}

/* ===== ?__CxxUnhandledExceptionFilter@@YGJPAU_EXCEPTION_POINTERS@@@Z ===== */
/* 6201E464..6201E4AA  70 B */
LONG __stdcall __CxxUnhandledExceptionFilter(struct _EXCEPTION_POINTERS *ExceptionInfo)
{
  PEXCEPTION_RECORD ExceptionRecord; // eax

  ExceptionRecord = ExceptionInfo->ExceptionRecord;
  if ( ExceptionInfo->ExceptionRecord->ExceptionCode == -529697949
    && ExceptionRecord->NumberParameters == 3
    && ExceptionRecord->ExceptionInformation[0] == 429065504 )
  {
    terminate();
  }
  if ( lpfn && _ValidateExecute((FARPROC)lpfn) )
    return lpfn(ExceptionInfo);
  else
    return 0;
}

/* ===== sub_6201E4AA ===== */
/* 6201E4AA..6201E4BB  17 B */
LONG (__stdcall *sub_6201E4AA())(struct _EXCEPTION_POINTERS *ExceptionInfo)
{
  LONG (__stdcall *result)(struct _EXCEPTION_POINTERS *); // eax

  result = SetUnhandledExceptionFilter(__CxxUnhandledExceptionFilter);
  lpfn = result;
  return result;
}

/* ===== sub_6201E4BB ===== */
/* 6201E4BB..6201E4C8  13 B */
LPTOP_LEVEL_EXCEPTION_FILTER sub_6201E4BB()
{
  return SetUnhandledExceptionFilter(lpfn);
}

/* ===== _abort ===== */
/* 6201E4C8..6201E4DF  23 B */
void __cdecl __noreturn abort()
{
  _NMSG_WRITE(0xAu);
  raise(22);
  _exit(3);
}

/* ===== ?_ValidateRead@@YAHPBXI@Z ===== */
/* 6201E4DF..6201E4FB  28 B */
BOOL __cdecl _ValidateRead(void *lp, UINT_PTR ucb)
{
  return !IsBadReadPtr(lp, ucb);
}

/* ===== ?_ValidateWrite@@YAHPAXI@Z ===== */
/* 6201E4FB..6201E517  28 B */
BOOL __cdecl _ValidateWrite(void *lp, UINT_PTR ucb)
{
  return !IsBadWritePtr(lp, ucb);
}

/* ===== ?_ValidateExecute@@YAHP6GHXZ@Z ===== */
/* 6201E517..6201E52F  24 B */
BOOL __cdecl _ValidateExecute(FARPROC lpfn)
{
  return !IsBadCodePtr(lpfn);
}

/* ===== ___crtGetStringTypeA ===== */
/* 6201E52F..6201E678  329 B */
BOOL __cdecl __crtGetStringTypeA(
        DWORD dwInfoType,
        LPCSTR lpSrcStr,
        int cchSrc,
        LPWORD lpCharType,
        UINT CodePage,
        LCID Locale,
        int a7)
{
  int v7; // eax
  LCID v8; // eax
  int v10; // eax
  size_t v11; // edi
  int v12; // eax
  void *v13; // esp
  int v14; // eax
  WCHAR v15[8]; // [esp+0h] [ebp-34h] BYREF
  WCHAR *v16; // [esp+10h] [ebp-24h]
  int cchWideChar; // [esp+14h] [ebp-20h]
  WORD CharType; // [esp+18h] [ebp-1Ch] BYREF
  CPPEH_RECORD ms_exc; // [esp+1Ch] [ebp-18h]

  v7 = dword_62030974;
  if ( !dword_62030974 )
  {
    if ( GetStringTypeW(1u, &String2, 1, &CharType) )
    {
      v7 = 1;
    }
    else
    {
      if ( !GetStringTypeA(0, 1u, String1, 1, &CharType) )
        return 0;
      v7 = 2;
    }
    dword_62030974 = v7;
  }
  if ( v7 != 2 )
  {
    if ( v7 == 1 )
    {
      if ( !CodePage )
        CodePage = dword_6203099C;
      v10 = MultiByteToWideChar(CodePage, a7 != 0 ? 9 : 1, lpSrcStr, cchSrc, 0, 0);
      cchWideChar = v10;
      if ( v10 )
      {
        v11 = 2 * v10;
        v12 = 2 * v10 + 3;
        LOBYTE(v12) = v12 & 0xFC;
        v13 = alloca(v12);
        ms_exc.old_esp = (DWORD)v15;
        v16 = v15;
        memset(v15, 0, v11);
        ms_exc.registration.TryLevel = -1;
        if ( v15 )
        {
          v14 = MultiByteToWideChar(CodePage, 1u, lpSrcStr, cchSrc, v15, cchWideChar);
          if ( v14 )
            return GetStringTypeW(dwInfoType, v15, v14, lpCharType);
        }
      }
    }
    return 0;
  }
  v8 = Locale;
  if ( !Locale )
    v8 = dword_6203098C;
  return GetStringTypeA(v8, dwInfoType, lpSrcStr, cchSrc, lpCharType);
}

/* ===== _setlocale ===== */
/* 6201E678..6201E8BE  582 B */
char *__cdecl setlocale(int Category, const char *Locale)
{
  char *v2; // ebx
  int v3; // eax
  char *all; // esi
  const char *v5; // edi
  char *i; // esi
  size_t v7; // eax
  const char **v8; // ebx
  const char *v9; // esi
  size_t v10; // eax
  size_t v11; // edi
  const char *v12; // edi
  bool v13; // zf
  const char **v14; // edi
  char Str1[132]; // [esp+8h] [ebp-88h] BYREF
  int v17; // [esp+8Ch] [ebp-4h]
  int Categorya; // [esp+98h] [ebp+8h]
  int Localea; // [esp+9Ch] [ebp+Ch]

  v2 = 0;
  if ( (unsigned int)Category <= 5 )
  {
    _lock(19);
    ++dword_62030B14;
    while ( dword_62030B18 )
      Sleep(1u);
    if ( Category )
    {
      if ( Locale )
      {
        v3 = _setlocale_set_cat((LPVOID)Category, (char *)Locale);
LABEL_45:
        all = (char *)v3;
        goto LABEL_46;
      }
      all = (&Destination)[3 * Category];
LABEL_46:
      _unlock(19);
LABEL_47:
      --dword_62030B14;
      return all;
    }
    v5 = Locale;
    v17 = 1;
    Categorya = 0;
    if ( Locale )
    {
      if ( *Locale == 76 && Locale[1] == 67 && Locale[2] == 95 )
      {
        for ( i = strpbrk(Locale, "=;"); i; i = strpbrk(v5, "=;") )
        {
          v7 = i - v5;
          v17 = i - v5;
          if ( i == v5 || *i == 59 )
            break;
          Localea = 1;
          v8 = (const char **)&off_6202F91C;
          while ( strncmp(*v8, v5, v7) || v17 != strlen(*v8) )
          {
            ++Localea;
            v8 += 3;
            if ( (int)v8 > (int)&off_6202F94C )
              break;
            v7 = v17;
          }
          v9 = i + 1;
          v10 = strcspn(v9, ";");
          v11 = v10;
          if ( !v10 && *v9 != 59 )
            break;
          if ( Localea <= 5 )
          {
            strncpy(Str1, v9, v10);
            Str1[v11] = 0;
            if ( _setlocale_set_cat((LPVOID)Localea, Str1) )
              ++Categorya;
          }
          v12 = &v9[v11];
          if ( *v12 )
          {
            v5 = v12 + 1;
            if ( *v5 )
              continue;
          }
          v13 = Categorya == 0;
          goto LABEL_31;
        }
        _unlock(19);
        all = 0;
        goto LABEL_47;
      }
      all = (char *)_expandlocale((char *)Locale, Str1, 0, 0);
      if ( !all )
        goto LABEL_46;
      v14 = (const char **)&Destination;
      do
      {
        if ( v14 != (const char **)&Destination )
        {
          if ( !strcmp(Str1, *v14) || _setlocale_set_cat(v2, Str1) )
            ++Categorya;
          else
            v17 = 0;
        }
        v14 += 3;
        ++v2;
      }
      while ( (int)v14 <= (int)&off_6202F950 );
      if ( v17 )
      {
        all = (char *)_setlocale_get_all();
        sub_62017455(Destination);
        Destination = 0;
        goto LABEL_46;
      }
      v13 = Categorya == 0;
LABEL_31:
      if ( v13 )
      {
        all = 0;
        goto LABEL_46;
      }
    }
    v3 = _setlocale_get_all();
    goto LABEL_45;
  }
  return 0;
}

/* ===== __setlocale_set_cat ===== */
/* 6201E8BE..6201E9D9  283 B */
char *__cdecl _setlocale_set_cat(LPVOID lpMem, char *Destination)
{
  size_t v3; // eax
  int *v4; // ebx
  char Str[132]; // [esp+Ch] [ebp-A4h] BYREF
  _BYTE v7[8]; // [esp+90h] [ebp-20h] BYREF
  int v8; // [esp+98h] [ebp-18h] BYREF
  int v9; // [esp+9Ch] [ebp-14h]
  _WORD Src[4]; // [esp+A0h] [ebp-10h] BYREF
  void *v11; // [esp+A8h] [ebp-8h]
  UINT v12; // [esp+ACh] [ebp-4h]
  char *lpMema; // [esp+B8h] [ebp+8h]
  char *Destinationa; // [esp+BCh] [ebp+Ch]

  if ( !_expandlocale(Destination, Str, Src, &v8) )
    return 0;
  v3 = strlen(Str);
  Destinationa = (char *)malloc(v3 + 1);
  if ( !Destinationa )
    return 0;
  v4 = &dword_62030984[(_DWORD)lpMem];
  lpMema = (&::Destination)[3 * (_DWORD)lpMem];
  v9 = *v4;
  v11 = (char *)dword_620309E4 + 6 * (_DWORD)lpMem;
  memcpy_0(v7, v11, 6u);
  v12 = dword_6203099C;
  (&::Destination)[3 * (_DWORD)lpMem] = strcpy(Destinationa, Str);
  *v4 = Src[0];
  memcpy_0(v11, Src, 6u);
  if ( lpMem == (LPVOID)2 )
    dword_6203099C = v8;
  if ( lpMem == (LPVOID)1 )
    dword_620309A0 = v8;
  if ( (*(&funcs_6201E98F + 3 * (_DWORD)lpMem))() )
  {
    (&::Destination)[3 * (_DWORD)lpMem] = lpMema;
    sub_62017455(Destinationa);
    *v4 = v9;
    dword_6203099C = v12;
    return 0;
  }
  if ( lpMema != (char *)&dword_6202F800 )
    sub_62017455(lpMema);
  return (&::Destination)[3 * (_DWORD)lpMem];
}

/* ===== __setlocale_get_all ===== */
/* 6201E9D9..6201EA92  185 B */
char *_setlocale_get_all()
{
  char *v0; // eax
  int v1; // ebp
  int *v2; // esi
  const char **v3; // ebx
  const char *v5; // [esp-Ch] [ebp-1Ch]

  v0 = Destination;
  v1 = 1;
  if ( !Destination )
  {
    v0 = (char *)malloc(0x351u);
    Destination = v0;
  }
  *v0 = 0;
  _strcats(Destination, 3);
  v2 = &off_6202F920;
  v3 = (const char **)&off_6202F920;
  do
  {
    strcat(Destination, ";");
    v5 = (const char *)v2[3];
    v2 += 3;
    if ( strcmp(*v3, v5) )
      v1 = 0;
    v3 = (const char **)v2;
    _strcats(Destination, 3);
  }
  while ( (int)v2 < (int)&off_6202F950 );
  if ( !v1 )
    return Destination;
  sub_62017455(Destination);
  Destination = 0;
  return (char *)off_6202F92C;
}

/* ===== __expandlocale ===== */
/* 6201EA92..6201EBAA  280 B */
char *__cdecl _expandlocale(char *Str2, char *Destination, _WORD *a3, _DWORD *a4)
{
  char *result; // eax
  char Source[136]; // [esp+Ch] [ebp-88h] BYREF

  if ( !Str2 )
    return 0;
  if ( *Str2 == 67 && !Str2[1] )
  {
    result = Destination;
    Destination[1] = 0;
    *Destination = 67;
    if ( a3 )
    {
      *a3 = 0;
      a3[1] = 0;
      a3[2] = 0;
    }
    if ( a4 )
      *a4 = 0;
    return result;
  }
  if ( strcmp(Str1, Str2) && strcmp(aC, Str2) )
  {
    if ( __lc_strtolc(Source, Str2) || !__get_qualified_locale(Source, &dword_62030978, Source) )
      return 0;
    dword_62030980 = (unsigned __int16)word_6203097C;
    __lc_lctostr(Str1, Source);
    if ( *Str2 )
      strcpy(aC, Str2);
    else
      strcpy(aC, Str1);
  }
  if ( a3 )
    memcpy_0(a3, &dword_62030978, 6u);
  if ( a4 )
    memcpy_0(a4, &dword_62030980, sizeof(_DWORD));
  strcpy(Destination, Str1);
  return Str1;
}

/* ===== sub_6201EBAA ===== */
/* 6201EBAA..6201EBAD  3 B */
int sub_6201EBAA()
{
  return 0;
}

/* ===== __strcats ===== */
/* 6201EBAD..6201EBD2  37 B */
char *__cdecl _strcats(char *Destination, int a2)
{
  int v2; // edi
  int *v3; // esi
  char *result; // eax
  const char *v5; // [esp-8h] [ebp-Ch]

  v2 = a2;
  if ( a2 > 0 )
  {
    v3 = &a2;
    do
    {
      v5 = (const char *)v3[1];
      ++v3;
      result = strcat(Destination, v5);
      --v2;
    }
    while ( v2 );
  }
  return result;
}

/* ===== ___lc_strtolc ===== */
/* 6201EBD2..6201EC9E  204 B */
int __cdecl __lc_strtolc(char *a1, char *Source)
{
  const char *v2; // esi
  int v4; // eax
  char v5; // bl
  const char *v6; // edi
  char *v7; // eax
  const char *v8; // [esp-8h] [ebp-14h]
  size_t v9; // [esp-4h] [ebp-10h]
  char *Sourcea; // [esp+18h] [ebp+Ch]

  memset(a1, 0, 0x88u);
  v2 = Source;
  if ( !*Source )
    return 0;
  if ( *Source == 46 && Source[1] )
  {
    strcpy(a1 + 128, Source + 1);
    return 0;
  }
  for ( Sourcea = 0; ; ++Sourcea )
  {
    v4 = strcspn(v2, "_.,");
    if ( !v4 )
      break;
    v5 = v2[v4];
    v6 = &v2[v4];
    if ( Sourcea )
    {
      if ( Sourcea == (char *)1 )
      {
        if ( v4 >= 64 || v5 == 95 )
          return -1;
        v9 = v4;
        v8 = v2;
        v7 = a1 + 64;
      }
      else
      {
        if ( Sourcea != (char *)2 || v5 && v5 != 44 )
          return -1;
        v9 = v4;
        v8 = v2;
        v7 = a1 + 128;
      }
      strncpy(v7, v8, v9);
    }
    else
    {
      if ( v4 >= 64 || v5 == 46 )
        return -1;
      strncpy(a1, v2, v4);
    }
    if ( v5 == 44 || !v5 )
      return 0;
    v2 = v6 + 1;
  }
  return -1;
}

/* ===== ___lc_lctostr ===== */
/* 6201EC9E..6201ECF1  83 B */
char *__cdecl __lc_lctostr(char *Destination, char *Source)
{
  char *result; // eax

  strcpy(Destination, Source);
  if ( Source[64] )
    _strcats(Destination, 2);
  result = Source + 128;
  if ( Source[128] )
    return _strcats(Destination, 2);
  return result;
}

/* ===== ___crtLCMapStringA ===== */
/* 6201ECF1..6201EF15  548 B */
int __cdecl __crtLCMapStringA(
        LCID Locale,
        DWORD dwMapFlags,
        LPCSTR lpSrcStr,
        int cchSrc,
        LPSTR lpDestStr,
        int cchDest,
        UINT CodePage,
        int a8)
{
  int v9; // eax
  int v10; // ebx
  int v11; // eax
  void *v12; // esp
  int v13; // eax
  int v14; // esi
  int v15; // eax
  void *v16; // esp
  int v17; // eax
  WCHAR v18[8]; // [esp+0h] [ebp-38h] BYREF
  int v19; // [esp+10h] [ebp-28h]
  LPWSTR lpWideCharStr; // [esp+14h] [ebp-24h]
  WCHAR *v21; // [esp+18h] [ebp-20h]
  int v22; // [esp+1Ch] [ebp-1Ch]
  CPPEH_RECORD ms_exc; // [esp+20h] [ebp-18h]

  if ( !dword_620309A4 )
  {
    if ( LCMapStringW(0, 0x100u, &String2, 1, 0, 0) )
    {
      dword_620309A4 = 1;
    }
    else
    {
      if ( !LCMapStringA(0, 0x100u, String1, 1, 0, 0) )
        return 0;
      dword_620309A4 = 2;
    }
  }
  if ( cchSrc > 0 )
    cchSrc = strncnt(lpSrcStr, cchSrc);
  if ( dword_620309A4 == 2 )
    return LCMapStringA(Locale, dwMapFlags, lpSrcStr, cchSrc, lpDestStr, cchDest);
  if ( dword_620309A4 != 1 )
    return 0;
  if ( !CodePage )
    CodePage = dword_6203099C;
  v9 = MultiByteToWideChar(CodePage, a8 != 0 ? 9 : 1, lpSrcStr, cchSrc, 0, 0);
  v10 = v9;
  v22 = v9;
  if ( !v9 )
    return 0;
  v11 = 2 * v9 + 3;
  LOBYTE(v11) = v11 & 0xFC;
  v12 = alloca(v11);
  ms_exc.old_esp = (DWORD)v18;
  lpWideCharStr = v18;
  ms_exc.registration.TryLevel = -1;
  if ( !v18 )
    return 0;
  if ( !MultiByteToWideChar(CodePage, 1u, lpSrcStr, cchSrc, lpWideCharStr, v10) )
    return 0;
  v13 = LCMapStringW(Locale, dwMapFlags, lpWideCharStr, v10, 0, 0);
  v14 = v13;
  v19 = v13;
  if ( !v13 )
    return 0;
  if ( (dwMapFlags & 0x400) != 0 )
  {
    if ( cchDest && (v13 > cchDest || !LCMapStringW(Locale, dwMapFlags, lpWideCharStr, v10, (LPWSTR)lpDestStr, cchDest)) )
      return 0;
  }
  else
  {
    v15 = 2 * v13 + 3;
    LOBYTE(v15) = v15 & 0xFC;
    v16 = alloca(v15);
    ms_exc.old_esp = (DWORD)v18;
    v21 = v18;
    ms_exc.registration.TryLevel = -1;
    if ( !v18 || !LCMapStringW(Locale, dwMapFlags, lpWideCharStr, v22, v18, v14) )
      return 0;
    v17 = cchDest
        ? WideCharToMultiByte(CodePage, 0x220u, v18, v14, lpDestStr, cchDest, 0, 0)
        : WideCharToMultiByte(CodePage, 0x220u, v18, v14, 0, 0, 0, 0);
    v14 = v17;
    if ( !v17 )
      return 0;
  }
  return v14;
}

/* ===== _strncnt ===== */
/* 6201EF15..6201EF40  43 B */
_BYTE *__cdecl strncnt(_BYTE *a1, int a2)
{
  _BYTE *v2; // eax
  int v3; // ecx

  v2 = a1;
  v3 = a2 - 1;
  if ( a2 )
  {
    do
    {
      if ( !*v2 )
        break;
      ++v2;
    }
    while ( v3-- );
  }
  if ( *v2 )
    return (_BYTE *)a2;
  else
    return (_BYTE *)(v2 - a1);
}

/* ===== _strchr ===== */
/* 6201EF50..6201F00C  188 B */
char *__cdecl strchr(const char *Str, int Val)
{
  const char *v2; // edx
  char v3; // cl
  int v4; // ecx
  int v5; // esi
  int v6; // eax
  unsigned int v7; // eax
  unsigned int v9; // eax
  unsigned int v10; // eax

  v2 = Str;
  if ( ((unsigned __int8)Str & 3) != 0 )
  {
    while ( 1 )
    {
      v3 = *v2++;
      if ( v3 == (_BYTE)Val )
        return (char *)(v2 - 1);
      if ( !v3 )
        return 0;
      if ( ((unsigned __int8)v2 & 3) == 0 )
        goto main_loop_1;
    }
  }
  else
  {
    while ( 1 )
    {
main_loop_1:
      while ( 1 )
      {
        v4 = (((unsigned __int8)Val << 8)
            | (unsigned __int8)Val
            | ((((unsigned __int8)Val << 8) | (unsigned __int8)Val) << 16))
           ^ *(_DWORD *)v2;
        v5 = *(_DWORD *)v2 + 2130640639;
        v6 = v5 ^ ~*(_DWORD *)v2;
        v2 += 4;
        if ( (((v4 + 2130640639) ^ ~v4) & 0x81010100) != 0 )
          break;
        v7 = v6 & 0x81010100;
        if ( v7 && ((v7 & 0x1010100) != 0 || (v5 & 0x80000000) == 0) )
          return 0;
      }
      v9 = *((_DWORD *)v2 - 1);
      if ( (_BYTE)v9 == (_BYTE)Val )
        break;
      if ( !(_BYTE)v9 )
        return 0;
      if ( BYTE1(v9) == (_BYTE)Val )
        return (char *)(v2 - 3);
      if ( !BYTE1(v9) )
        return 0;
      v10 = HIWORD(v9);
      if ( (_BYTE)v10 == (_BYTE)Val )
        return (char *)(v2 - 2);
      if ( !(_BYTE)v10 )
        return 0;
      if ( BYTE1(v10) == (_BYTE)Val )
        return (char *)(v2 - 1);
      if ( !BYTE1(v10) )
        return 0;
    }
    return (char *)(v2 - 4);
  }
}

/* ===== _strstr ===== */
/* 6201F010..6201F090  128 B */
char *__cdecl strstr(const char *Str, const char *SubStr)
{
  char v2; // dl
  const char *v3; // edi
  char v4; // dh
  const char *v5; // ecx
  char *v6; // esi
  char v7; // al
  char v9; // ah
  char v10; // al
  char v11; // al

  v2 = *SubStr;
  v3 = Str;
  if ( !*SubStr )
    return (char *)Str;
  v4 = SubStr[1];
  if ( !v4 )
    JUMPOUT(0x6201EF56);
findnext:
  v5 = SubStr;
  v6 = (char *)(v3 + 1);
  if ( *v3 == v2 )
    goto first_char_found;
  if ( *v3 )
  {
    while ( 2 )
    {
      v7 = *v6++;
      while ( v7 == v2 )
      {
first_char_found:
        v7 = *v6++;
        if ( v7 == v4 )
        {
          v3 = v6 - 1;
          while ( 1 )
          {
            v9 = v5[2];
            if ( !v9 )
              break;
            v10 = *v6;
            v6 += 2;
            if ( v10 != v9 )
              goto findnext;
            v11 = v5[3];
            if ( !v11 )
              break;
            v5 += 2;
            if ( v11 != *(v6 - 1) )
              goto findnext;
          }
          return (char *)(v3 - 1);
        }
      }
      if ( v7 )
        continue;
      break;
    }
  }
  return 0;
}

/* ===== _strncmp ===== */
/* 6201F090..6201F0C8  56 B */
int __cdecl strncmp(const char *Str1, const char *Str2, size_t MaxCount)
{
  size_t v3; // ecx
  const char *v4; // edi
  bool v5; // zf
  size_t v6; // ecx
  const char *v7; // edi
  unsigned __int8 v9; // al

  v3 = MaxCount;
  if ( MaxCount )
  {
    v4 = Str1;
    do
    {
      if ( !v3 )
        break;
      v5 = *v4++ == 0;
      --v3;
    }
    while ( !v5 );
    v6 = MaxCount - v3;
    v7 = Str1;
    do
    {
      if ( !v6 )
        break;
      v5 = *Str2++ == *v7++;
      --v6;
    }
    while ( v5 );
    v9 = *(Str2 - 1);
    v3 = 0;
    if ( v9 > (unsigned int)*(v7 - 1) )
      return ~v3;
    if ( v9 != *(v7 - 1) )
    {
      v3 = -2;
      return ~v3;
    }
  }
  return v3;
}

/* ===== __statusfp ===== */
/* 6201F0C8..6201F0DB  19 B */
unsigned int __cdecl _statusfp()
{
  return _abstract_sw();
}

/* ===== __clearfp ===== */
/* 6201F0DB..6201F0EF  20 B */
unsigned int __cdecl _clearfp()
{
  __asm { fnclex; Clear Exceptions (no wait) }
  return _abstract_sw();
}

/* ===== __control87 ===== */
/* 6201F0EF..6201F124  53 B */
unsigned int __cdecl _control87(unsigned int NewValue, unsigned int Mask)
{
  unsigned int v2; // esi

  v2 = Mask & NewValue | ~Mask & _abstract_cw();
  _hw_cw(v2);
  return v2;
}

/* ===== __controlfp ===== */
/* 6201F124..6201F13A  22 B */
unsigned int __cdecl _controlfp(unsigned int NewValue, unsigned int Mask)
{
  return _control87(NewValue, Mask & 0xFFF7FFFF);
}

/* ===== __fpreset ===== */
/* 6201F13A..6201F165  43 B */
void __cdecl _fpreset()
{
  _DWORD *v0; // esi
  _DWORD *v1; // eax

  v0 = *__pxcptinfoptrs();
  __asm { fninit; Initialize Processor (no wait) }
  _setdefaultprecision();
  if ( v0 )
  {
    v1 = (_DWORD *)v0[1];
    if ( (*v1 & 0x10008) != 0 )
    {
      v1[8] = 0;
      v1[9] = 0xFFFF;
    }
  }
}

/* ===== __abstract_cw ===== */
/* 6201F165..6201F1F7  146 B */
char __cdecl _abstract_cw(char a1)
{
  char result; // al

  result = 0;
  if ( (a1 & 1) != 0 )
    result = 16;
  if ( (a1 & 4) != 0 )
    result |= 8u;
  if ( (a1 & 8) != 0 )
    result |= 4u;
  if ( (a1 & 0x10) != 0 )
    result |= 2u;
  if ( (a1 & 0x20) != 0 )
    return result | 1;
  return result;
}

/* ===== __hw_cw ===== */
/* 6201F1F7..6201F280  137 B */
char __cdecl _hw_cw(int a1)
{
  char result; // al

  result = (a1 & 0x10) != 0;
  if ( (a1 & 8) != 0 )
    result |= 4u;
  if ( (a1 & 4) != 0 )
    result |= 8u;
  if ( (a1 & 2) != 0 )
    result |= 0x10u;
  if ( (a1 & 1) != 0 )
    result |= 0x20u;
  if ( (a1 & 0x80000) != 0 )
    return result | 2;
  return result;
}

/* ===== __abstract_sw ===== */
/* 6201F280..6201F2B5  53 B */
char __cdecl _abstract_sw(char a1)
{
  char result; // al

  result = 0;
  if ( (a1 & 1) != 0 )
    result = 16;
  if ( (a1 & 4) != 0 )
    result |= 8u;
  if ( (a1 & 8) != 0 )
    result |= 4u;
  if ( (a1 & 0x10) != 0 )
    result |= 2u;
  if ( (a1 & 0x20) != 0 )
    return result | 1;
  return result;
}

/* ===== __tolower ===== */
/* 6201F2B5..6201F2BD  8 B */
int __cdecl _tolower(int C)
{
  return C + 32;
}

/* ===== _tolower ===== */
/* 6201F2BD..6201F32C  111 B */
int __cdecl tolower(int C)
{
  int v1; // ebx
  int result; // eax
  int Ca; // [esp+8h] [ebp+4h]

  v1 = 0;
  if ( dword_6203098C )
  {
    InterlockedIncrement(&dword_62030B18);
    if ( dword_62030B14 )
    {
      InterlockedDecrement(&dword_62030B18);
      _lock(19);
      v1 = 1;
    }
    Ca = tolower_0(C);
    if ( v1 )
      _unlock(19);
    else
      InterlockedDecrement(&dword_62030B18);
    return Ca;
  }
  else
  {
    result = C;
    if ( C >= 65 && C <= 90 )
      return C + 32;
  }
  return result;
}

/* ===== _tolower_0 ===== */
/* 6201F32C..6201F3F7  203 B */
int __cdecl tolower_0(int C)
{
  int result; // eax
  int v2; // ebx
  int v3; // eax
  int v4; // eax
  int v5; // eax
  CHAR DestStr[4]; // [esp+Ch] [ebp-4h] BYREF

  if ( dword_6203098C )
  {
    v2 = C;
    if ( (C >= 256 || (cbMultiByte <= 1 ? (v3 = *((_BYTE *)off_6202D294 + 2 * C) & 1) : (v3 = _isctype(C, 1)), v3))
      && (*((char *)off_6202D294 + 2 * BYTE1(v2) + 1) >= 0
        ? (LOWORD(C) = (unsigned __int8)v2, v4 = 1)
        : (LOBYTE(C) = BYTE1(v2), *(_WORD *)((char *)&C + 1) = (unsigned __int8)v2, v4 = 2),
          (v5 = __crtLCMapStringA(dword_6203098C, 0x100u, (LPCSTR)&C, v4, DestStr, 3, 0, 1)) != 0) )
    {
      if ( v5 == 1 )
        return (unsigned __int8)DestStr[0];
      else
        return *(unsigned __int16 *)DestStr;
    }
    else
    {
      return v2;
    }
  }
  else
  {
    result = C;
    if ( C >= 65 && C <= 90 )
      return C + 32;
  }
  return result;
}

/* ===== __ZeroTail ===== */
/* 6201F3F7..6201F440  73 B */
int __cdecl _ZeroTail(int a1, int a2)
{
  int v2; // esi
  _DWORD *i; // eax

  if ( (~(-1 << (31 - a2 % 32)) & *(_DWORD *)(a1 + 4 * (a2 / 32))) == 0 )
  {
    v2 = a2 / 32 + 1;
    if ( v2 >= 3 )
      return 1;
    for ( i = (_DWORD *)(a1 + 4 * v2); !*i; ++i )
    {
      if ( ++v2 >= 3 )
        return 1;
    }
  }
  return 0;
}

/* ===== __IncMan ===== */
/* 6201F440..6201F496  86 B */
int __cdecl _IncMan(int a1, int a2)
{
  int result; // eax
  int v3; // esi
  _DWORD *v4; // edi

  result = __addl(*(_DWORD *)(a1 + 4 * (a2 / 32)), 1 << (31 - a2 % 32), a1 + 4 * (a2 / 32));
  v3 = a2 / 32 - 1;
  if ( v3 >= 0 )
  {
    v4 = (_DWORD *)(a1 + 4 * v3);
    do
    {
      if ( !result )
        break;
      result = __addl(*v4, 1, v4);
      --v3;
      --v4;
    }
    while ( v3 >= 0 );
  }
  return result;
}

/* ===== __RoundMan ===== */
/* 6201F496..6201F522  140 B */
int __cdecl _RoundMan(int a1, int a2)
{
  int v2; // edi
  int v4; // edx
  _DWORD *v5; // eax
  char v6; // si
  int v8; // [esp+Ch] [ebp-8h]
  int v9; // [esp+10h] [ebp-4h]
  _DWORD *v10; // [esp+20h] [ebp+Ch]

  v2 = a2 - 1;
  v9 = 0;
  v4 = a2 % 32;
  v8 = a2 / 32;
  v5 = (_DWORD *)(a1 + 4 * (a2 / 32));
  v10 = v5;
  v6 = 31 - v4;
  if ( ((1 << (31 - v4)) & *v5) != 0 )
  {
    if ( !_ZeroTail(a1, a2 + 1) )
      v9 = _IncMan(a1, v2);
    v5 = v10;
  }
  *v5 &= -1 << v6;
  if ( v8 + 1 < 3 )
    memset((void *)(a1 + 4 * (v8 + 1)), 0, 4 * (3 - (v8 + 1)));
  return v9;
}

/* ===== __CopyMan ===== */
/* 6201F522..6201F53D  27 B */
_DWORD *__cdecl _CopyMan(int a1, _DWORD *a2)
{
  _DWORD *result; // eax
  int v3; // edx

  result = a2;
  v3 = 3;
  do
  {
    *(_DWORD *)((char *)result + a1 - (_DWORD)a2) = *result;
    ++result;
    --v3;
  }
  while ( v3 );
  return result;
}

/* ===== __FillZeroMan ===== */
/* 6201F53D..6201F549  12 B */
int __cdecl _FillZeroMan(_DWORD *a1)
{
  int result; // eax

  result = 0;
  *a1 = 0;
  a1[1] = 0;
  a1[2] = 0;
  return result;
}

/* ===== __IsZeroMan ===== */
/* 6201F549..6201F564  27 B */
int __cdecl _IsZeroMan(_DWORD *a1)
{
  int v2; // ecx

  v2 = 0;
  while ( !*a1 )
  {
    ++v2;
    ++a1;
    if ( v2 >= 3 )
      return 1;
  }
  return 0;
}

/* ===== __ShrMan ===== */
/* 6201F564..6201F5F1  141 B */
int *__cdecl _ShrMan(int *a1, int a2)
{
  int *v2; // edi
  int v3; // edx
  bool v4; // zf
  int v5; // ebx
  int i; // ecx
  int *result; // eax
  int v8; // [esp+Ch] [ebp-Ch]
  int v9; // [esp+10h] [ebp-8h]
  int v10; // [esp+14h] [ebp-4h]
  int v11; // [esp+24h] [ebp+Ch]

  v2 = a1;
  v10 = 3;
  v8 = a2 / 32;
  v3 = a2 % 32;
  v11 = 0;
  do
  {
    v9 = ~(-1 << v3) & *v2;
    *v2 = v11 | ((unsigned int)*v2 >> v3);
    ++v2;
    v4 = v10-- == 1;
    v11 = v9 << (32 - v3);
  }
  while ( !v4 );
  v5 = 2;
  for ( i = 2; i >= 0; --i )
  {
    if ( v5 < v8 )
    {
      result = a1;
      a1[i] = 0;
    }
    else
    {
      result = *(int **)((char *)a1 + i * 4 - 4 * v8);
      a1[i] = (int)result;
    }
    --v5;
  }
  return result;
}

/* ===== __ld12cvt ===== */
/* 6201F5F1..6201F75D  364 B */
int __cdecl _ld12cvt(unsigned __int16 *a1, unsigned int *a2, int *a3)
{
  unsigned __int16 v4; // bx
  unsigned int v5; // ecx
  int v6; // eax
  int v7; // ebx
  int v8; // esi
  int result; // eax
  int v10; // eax
  int v11; // esi
  int v12; // esi
  int v13; // edi
  unsigned int v14; // esi
  unsigned int v15; // edx
  int v16; // [esp-8h] [ebp-2Ch]
  int v17; // [esp-4h] [ebp-28h]
  int v18; // [esp-4h] [ebp-28h]
  _DWORD v19[3]; // [esp+Ch] [ebp-18h] BYREF
  int v20; // [esp+18h] [ebp-Ch] BYREF
  unsigned int v21; // [esp+1Ch] [ebp-8h]
  int v22; // [esp+20h] [ebp-4h]
  int v23; // [esp+2Ch] [ebp+8h]

  v4 = a1[5];
  v23 = v4 & 0x8000;
  v20 = *(_DWORD *)(a1 + 3);
  v5 = *(_DWORD *)(a1 + 1);
  v6 = *a1;
  v7 = (v4 & 0x7FFF) - 0x3FFF;
  v21 = v5;
  v22 = v6 << 16;
  if ( v7 != -16383 )
  {
    _CopyMan((int)v19, &v20);
    if ( _RoundMan((int)&v20, a3[2]) )
      ++v7;
    v10 = a3[1];
    if ( v7 >= v10 - a3[2] )
    {
      if ( v7 > v10 )
      {
        if ( v7 >= *a3 )
        {
          _FillZeroMan(&v20);
          v16 = a3[3];
          HIBYTE(v20) |= 0x80u;
          _ShrMan(&v20, v16);
          v8 = *a3 + a3[5];
          v17 = 1;
          goto LABEL_5;
        }
        v18 = a3[3];
        v12 = a3[5];
        HIBYTE(v20) &= ~0x80u;
        v8 = v7 + v12;
        _ShrMan(&v20, v18);
        goto LABEL_16;
      }
      v11 = v10 - v7;
      _CopyMan((int)&v20, v19);
      _ShrMan(&v20, v11);
      _RoundMan((int)&v20, a3[2]);
      _ShrMan(&v20, a3[3] + 1);
    }
    else
    {
      _FillZeroMan(&v20);
    }
    v8 = 0;
    goto LABEL_4;
  }
  v8 = 0;
  if ( !_IsZeroMan(&v20) )
  {
    _FillZeroMan(&v20);
LABEL_4:
    v17 = 2;
LABEL_5:
    result = v17;
    goto LABEL_17;
  }
LABEL_16:
  result = 0;
LABEL_17:
  v13 = a3[4];
  v14 = v20 | (v23 != 0 ? 0x80000000 : 0) | (v8 << (31 - *((_BYTE *)a3 + 12)));
  if ( v13 == 64 )
  {
    v15 = v21;
    a2[1] = v14;
    *a2 = v15;
  }
  else if ( v13 == 32 )
  {
    *a2 = v14;
  }
  return result;
}

/* ===== sub_6201F75D ===== */
/* 6201F75D..6201F773  22 B */
int __cdecl sub_6201F75D(unsigned __int16 *a1, unsigned int *a2)
{
  return _ld12cvt(a1, a2, dword_6202F960);
}

/* ===== sub_6201F773 ===== */
/* 6201F773..6201F789  22 B */
int __cdecl sub_6201F773(unsigned __int16 *a1, unsigned int *a2)
{
  return _ld12cvt(a1, a2, dword_6202F978);
}

/* ===== __ld12told ===== */
/* 6201F789..6201F803  122 B */
int __cdecl _ld12told(unsigned __int16 *a1, int a2)
{
  unsigned __int16 v2; // si
  __int16 v3; // di
  int v4; // ecx
  __int16 v5; // si
  unsigned int v6; // ecx
  int v7; // ecx
  unsigned int v9; // [esp+8h] [ebp-10h] BYREF
  int v10; // [esp+Ch] [ebp-Ch]
  int v11; // [esp+10h] [ebp-8h]
  int v12; // [esp+14h] [ebp-4h]

  v12 = 0;
  v2 = a1[5];
  v3 = v2 & 0x8000;
  v9 = *(_DWORD *)(a1 + 3);
  v4 = *(_DWORD *)(a1 + 1);
  v11 = *a1 << 16;
  v5 = v2 & 0x7FFF;
  v10 = v4;
  if ( _RoundMan((int)&v9, 64) )
  {
    v6 = 0x80000000;
    ++v5;
  }
  else
  {
    v6 = v9;
  }
  if ( v5 == 0x7FFF )
    v12 = 1;
  *(_DWORD *)(a2 + 4) = v6;
  v7 = v10;
  *(_WORD *)(a2 + 8) = v5 | v3;
  *(_DWORD *)a2 = v7;
  return v12;
}

/* ===== sub_6201F803 ===== */
/* 6201F803..6201F830  45 B */
int __cdecl sub_6201F803(unsigned int *a1, int a2)
{
  unsigned __int16 v3[6]; // [esp+0h] [ebp-Ch] BYREF

  __strgtold12(v3, &a2, a2, 0, 0, 0, 0);
  return sub_6201F75D(v3, a1);
}

/* ===== __atoldbl ===== */
/* 6201F830..6201F85E  46 B */
int __cdecl _atoldbl(_LDOUBLE *Result, char *String)
{
  unsigned __int16 v3[6]; // [esp+0h] [ebp-Ch] BYREF

  __strgtold12(v3, &String, String, 1, 0, 0, 0);
  return _ld12told(v3, (int)Result);
}

/* ===== sub_6201F85E ===== */
/* 6201F85E..6201F88B  45 B */
int __cdecl sub_6201F85E(unsigned int *a1, int a2)
{
  unsigned __int16 v3[6]; // [esp+0h] [ebp-Ch] BYREF

  __strgtold12(v3, &a2, a2, 0, 0, 0, 0);
  return sub_6201F773(v3, a1);
}

/* ===== __fptostr ===== */
/* 6201F88B..6201F902  119 B */
char *__cdecl _fptostr(char *a1, char *a2, int a3)
{
  int v3; // edx
  int v4; // ebx
  char *v6; // ecx
  const char *v7; // edi
  char *result; // eax
  char v9; // dl
  size_t v10; // eax
  char *v11; // [esp+14h] [ebp+8h]

  v3 = a3;
  v4 = (int)a2;
  v6 = *(char **)(a3 + 12);
  v7 = a1 + 1;
  *a1 = 48;
  result = a1 + 1;
  if ( (int)a2 > 0 )
  {
    v11 = a2;
    v4 = 0;
    do
    {
      v9 = *v6;
      if ( *v6 )
        ++v6;
      else
        v9 = 48;
      *result++ = v9;
      --v11;
    }
    while ( v11 );
    v3 = a3;
  }
  *result = 0;
  if ( v4 >= 0 && *v6 >= 53 )
  {
    while ( *--result == 57 )
      *result = 48;
    ++*result;
  }
  if ( *a1 == 49 )
  {
    ++*(_DWORD *)(v3 + 4);
  }
  else
  {
    v10 = strlen(v7);
    return (char *)memcpy(a1, v7, v10 + 1);
  }
  return result;
}

/* ===== __fltout2 ===== */
/* 6201F902..6201F95E  92 B */
_DWORD *__cdecl _fltout2(char a1, int a2, _DWORD *a3, char *Destination)
{
  int v4; // eax
  _DWORD *v5; // esi
  char *v6; // edi
  __int16 v8; // [esp-10h] [ebp-40h]
  __int16 v9; // [esp+8h] [ebp-28h] BYREF
  char v10; // [esp+Ah] [ebp-26h]
  char Source[24]; // [esp+Ch] [ebp-24h] BYREF
  _DWORD v12[2]; // [esp+24h] [ebp-Ch] BYREF
  __int16 v13; // [esp+2Ch] [ebp-4h]

  __dtold(v12, &a1);
  v8 = v13;
  v4 = _I10_OUTPUT(v12[0], v12[1], v8, 17, 0, &v9);
  v5 = a3;
  v6 = Destination;
  a3[2] = v4;
  *v5 = v10;
  v5[1] = v9;
  strcpy(v6, Source);
  v5[3] = v6;
  return v5;
}

/* ===== ___dtold ===== */
/* 6201F95E..6201FA14  182 B */
int __usercall __dtold@<eax>(unsigned int a1@<eax>, int a2, int *a3)
{
  int v4; // ecx
  int v5; // eax
  unsigned int v6; // edx
  int v7; // eax
  __int16 v8; // di
  int result; // eax
  int v10; // ecx
  int v11; // ecx
  unsigned __int64 v12; // rcx
  unsigned int v13; // [esp+Ch] [ebp-4h]
  __int16 v14; // [esp+1Ch] [ebp+Ch]

  LOWORD(a1) = *((_WORD *)a3 + 3);
  v4 = (a1 >> 4) & 0x7FF;
  v14 = a1 & 0x8000;
  v5 = a3[1];
  v6 = *a3;
  v7 = v5 & 0xFFFFF;
  v13 = 0x80000000;
  if ( (_WORD)v4 )
  {
    if ( (unsigned __int16)v4 == 2047 )
      v8 = 0x7FFF;
    else
      v8 = v4 + 15360;
  }
  else
  {
    if ( !v7 && !v6 )
    {
      result = a2;
      *(_DWORD *)(a2 + 4) = 0;
      *(_DWORD *)a2 = 0;
      *(_WORD *)(a2 + 8) = 0;
      return result;
    }
    v8 = v4 + 15361;
    v13 = 0;
  }
  v10 = (v7 << 11) | (v6 >> 21);
  result = a2;
  v11 = v13 | v10;
  *(_DWORD *)(a2 + 4) = v11;
  *(_DWORD *)a2 = v6 << 11;
  while ( (v11 & 0x80000000) == 0 )
  {
    v12 = 2 * __PAIR64__(v11, *(_DWORD *)a2);
    *(_QWORD *)a2 = v12;
    --v8;
    v11 = HIDWORD(v12);
  }
  *(_WORD *)(a2 + 8) = v8 | v14;
  return result;
}

/* ===== __fptrap ===== */
/* 6201FA14..6201FA1B  7 B */
void __noreturn _fptrap()
{
  _amsg_exit(2u);
}

/* ===== __alloc_osfhnd ===== */
/* 6201FA1D..6201FB40  291 B */
int _alloc_osfhnd()
{
  int v0; // edi
  int v1; // ebx
  int *v2; // ebp
  unsigned int v3; // esi
  unsigned int i; // eax
  char *v5; // eax
  int *v6; // ecx
  unsigned int v7; // edx
  int v9; // [esp+10h] [ebp-8h]
  int v10; // [esp+14h] [ebp-4h]

  v0 = -1;
  _lock(18);
  v1 = 0;
  v9 = 0;
  v10 = 0;
  v2 = dword_62030B20;
  while ( 1 )
  {
    v3 = *v2;
    if ( !*v2 )
      break;
    for ( i = v3 + 1152; v3 < i; i = *v2 + 1152 )
    {
      if ( (*(_BYTE *)(v3 + 4) & 1) == 0 )
      {
        if ( !*(_DWORD *)(v3 + 8) )
        {
          _lock(17);
          if ( !*(_DWORD *)(v3 + 8) )
          {
            InitializeCriticalSection((LPCRITICAL_SECTION)(v3 + 12));
            ++*(_DWORD *)(v3 + 8);
          }
          _unlock(17);
        }
        EnterCriticalSection((LPCRITICAL_SECTION)(v3 + 12));
        if ( (*(_BYTE *)(v3 + 4) & 1) == 0 )
        {
          *(_DWORD *)v3 = -1;
          v0 = v10 + (int)(v3 - *v2) / 36;
          if ( v0 != -1 )
            goto LABEL_22;
          v1 = v9;
          break;
        }
        LeaveCriticalSection((LPCRITICAL_SECTION)(v3 + 12));
        v1 = v9;
      }
      v3 += 36;
    }
    v10 += 32;
    ++v2;
    v9 = ++v1;
    if ( (int)v2 >= (int)&uNumber )
      goto LABEL_22;
  }
  v5 = (char *)malloc(0x480u);
  if ( v5 )
  {
    uNumber += 32;
    v6 = &dword_62030B20[v1];
    v7 = (unsigned int)(v5 + 1152);
    *v6 = (int)v5;
    while ( (unsigned int)v5 < v7 )
    {
      v5[4] = 0;
      *(_DWORD *)v5 = -1;
      *((_DWORD *)v5 + 2) = 0;
      v5[5] = 10;
      v5 += 36;
      v7 = *v6 + 1152;
    }
    v0 = 32 * v1;
    _lock_fhandle(32 * v1);
  }
LABEL_22:
  _unlock(18);
  return v0;
}

/* ===== __set_osfhnd ===== */
/* 6201FB40..6201FBBC  124 B */
int __cdecl _set_osfhnd(int a1, HANDLE hHandle)
{
  int *v2; // edi

  if ( a1 < uNumber && (v2 = &dword_62030B20[a1 >> 5], *(_DWORD *)(*v2 + 36 * (a1 & 0x1F)) == -1) )
  {
    if ( dword_620307E4 == 1 )
    {
      if ( a1 )
      {
        if ( a1 == 1 )
        {
          SetStdHandle(0xFFFFFFF5, hHandle);
        }
        else if ( a1 == 2 )
        {
          SetStdHandle(0xFFFFFFF4, hHandle);
        }
      }
      else
      {
        SetStdHandle(0xFFFFFFF6, hHandle);
      }
    }
    *(_DWORD *)(*v2 + 36 * (a1 & 0x1F)) = hHandle;
    return 0;
  }
  else
  {
    *_errno() = 9;
    *__doserrno() = 0;
    return -1;
  }
}

/* ===== __free_osfhnd ===== */
/* 6201FBBC..6201FC3B  127 B */
int __cdecl _free_osfhnd(int a1)
{
  int *v1; // edi
  int v2; // eax

  if ( a1 >= uNumber
    || (v1 = &dword_62030B20[a1 >> 5], v2 = 36 * (a1 & 0x1F) + *v1, (*(_BYTE *)(v2 + 4) & 1) == 0)
    || *(_DWORD *)v2 == -1 )
  {
    *_errno() = 9;
    *__doserrno() = 0;
    return -1;
  }
  else
  {
    if ( dword_620307E4 == 1 )
    {
      if ( a1 )
      {
        if ( a1 == 1 )
        {
          SetStdHandle(0xFFFFFFF5, 0);
        }
        else if ( a1 == 2 )
        {
          SetStdHandle(0xFFFFFFF4, 0);
        }
      }
      else
      {
        SetStdHandle(0xFFFFFFF6, 0);
      }
    }
    *(_DWORD *)(*v1 + 36 * (a1 & 0x1F)) = -1;
    return 0;
  }
}

/* ===== __get_osfhandle ===== */
/* 6201FC3B..6201FC7D  66 B */
intptr_t __cdecl _get_osfhandle(int FileHandle)
{
  int v1; // eax

  if ( FileHandle < uNumber )
  {
    v1 = dword_62030B20[FileHandle >> 5] + 36 * (FileHandle & 0x1F);
    if ( (*(_BYTE *)(v1 + 4) & 1) != 0 )
      return *(_DWORD *)v1;
  }
  *_errno() = 9;
  *__doserrno() = 0;
  return -1;
}

/* ===== __open_osfhandle ===== */
/* 6201FC7D..6201FD24  167 B */
int __cdecl _open_osfhandle(intptr_t OSFileHandle, int Flags)
{
  char v2; // bl
  DWORD FileType; // eax
  DWORD LastError; // eax
  int v5; // eax
  int v6; // esi

  v2 = 0;
  if ( (Flags & 8) != 0 )
    v2 = 32;
  if ( (Flags & 0x4000) != 0 )
    v2 |= 0x80u;
  if ( (Flags & 0x80u) != 0 )
    v2 |= 0x10u;
  FileType = GetFileType((HANDLE)OSFileHandle);
  switch ( FileType )
  {
    case 0u:
      LastError = GetLastError();
      _dosmaperr(LastError);
      return -1;
    case 2u:
      v2 |= 0x40u;
      break;
    case 3u:
      v2 |= 8u;
      break;
  }
  v5 = _alloc_osfhnd();
  v6 = v5;
  if ( v5 == -1 )
  {
    *_errno() = 24;
    *__doserrno() = 0;
    return -1;
  }
  _set_osfhnd(v5, (HANDLE)OSFileHandle);
  *(_BYTE *)(dword_62030B20[v6 >> 5] + 36 * (v6 & 0x1F) + 4) = v2 | 1;
  _unlock_fhandle(v6);
  return v6;
}

/* ===== __lock_fhandle ===== */
/* 6201FD24..6201FD83  95 B */
void __cdecl _lock_fhandle(int a1)
{
  int v1; // edi
  int v2; // esi

  v1 = 36 * (a1 & 0x1F);
  v2 = v1 + dword_62030B20[a1 >> 5];
  if ( !*(_DWORD *)(v2 + 8) )
  {
    _lock(17);
    if ( !*(_DWORD *)(v2 + 8) )
    {
      InitializeCriticalSection((LPCRITICAL_SECTION)(v2 + 12));
      ++*(_DWORD *)(v2 + 8);
    }
    _unlock(17);
  }
  EnterCriticalSection((LPCRITICAL_SECTION)(dword_62030B20[a1 >> 5] + v1 + 12));
}

/* ===== __unlock_fhandle ===== */
/* 6201FD83..6201FDA5  34 B */
void __cdecl _unlock_fhandle(int a1)
{
  LeaveCriticalSection((LPCRITICAL_SECTION)(dword_62030B20[a1 >> 5] + 36 * (a1 & 0x1F) + 12));
}

/* ===== __sopen ===== */
/* 6201FDBC..6202008B  719 B */
int _sopen(const char *FileName, int OpenFlag, int ShareFlag, ...)
{
  unsigned int v3; // ecx
  DWORD v5; // esi
  int v6; // ebx
  HANDLE v7; // eax
  void *v8; // esi
  DWORD LastError; // eax
  int v10; // esi
  DWORD FileType; // eax
  int *v12; // edi
  char v13; // cl
  int v14; // esi
  bool v15; // zf
  struct _SECURITY_ATTRIBUTES SecurityAttributes; // [esp+Ch] [ebp-1Ch] BYREF
  DWORD dwShareMode; // [esp+18h] [ebp-10h]
  DWORD dwDesiredAccess; // [esp+1Ch] [ebp-Ch]
  DWORD dwCreationDisposition; // [esp+20h] [ebp-8h]
  char v20; // [esp+27h] [ebp-1h]
  char lpFileName_3; // [esp+33h] [ebp+Bh]
  int v22; // [esp+3Ch] [ebp+14h]
  va_list va; // [esp+40h] [ebp+18h] BYREF

  va_start(va, ShareFlag);
  v22 = va_arg(va, _DWORD);
  SecurityAttributes.nLength = 12;
  SecurityAttributes.lpSecurityDescriptor = 0;
  if ( (OpenFlag & 0x80u) == 0 )
  {
    v20 = 0;
    SecurityAttributes.bInheritHandle = 1;
  }
  else
  {
    SecurityAttributes.bInheritHandle = 0;
    v20 = 16;
  }
  if ( (OpenFlag & 0x8000) == 0 && ((OpenFlag & 0x4000) != 0 || dword_62030A2C != 0x8000) )
    v20 |= 0x80u;
  if ( (OpenFlag & 3) != 0 )
  {
    if ( (OpenFlag & 3) == 1 )
    {
      dwDesiredAccess = 0x40000000;
    }
    else
    {
      if ( (OpenFlag & 3) != 2 )
        goto LABEL_34;
      dwDesiredAccess = -1073741824;
    }
  }
  else
  {
    dwDesiredAccess = 0x80000000;
  }
  switch ( ShareFlag )
  {
    case 16:
      dwShareMode = 0;
      break;
    case 32:
      dwShareMode = 1;
      break;
    case 48:
      dwShareMode = 2;
      break;
    case 64:
      dwShareMode = 3;
      break;
    default:
LABEL_34:
      *_errno() = 22;
      *__doserrno() = 0;
      return -1;
  }
  v3 = OpenFlag & 0x700;
  if ( v3 > 0x400 )
  {
    if ( v3 != 1280 )
    {
      if ( v3 == 1536 )
        goto LABEL_35;
      if ( v3 != 1792 )
        goto LABEL_34;
    }
    dwCreationDisposition = 1;
    goto LABEL_37;
  }
  if ( v3 == 1024 || (OpenFlag & 0x700) == 0 )
  {
    dwCreationDisposition = 3;
    goto LABEL_37;
  }
  if ( v3 == 256 )
  {
    dwCreationDisposition = 4;
    goto LABEL_37;
  }
  if ( v3 == 512 )
  {
LABEL_35:
    dwCreationDisposition = 5;
    goto LABEL_37;
  }
  if ( v3 != 768 )
    goto LABEL_34;
  dwCreationDisposition = 2;
LABEL_37:
  v5 = 128;
  if ( (OpenFlag & 0x100) != 0 && (v22 & ~(_BYTE)dword_6203078C & 0x80u) == 0 )
    v5 = 1;
  if ( (OpenFlag & 0x40) != 0 )
  {
    v5 |= 0x4000000u;
    BYTE2(dwDesiredAccess) |= 1u;
  }
  if ( (OpenFlag & 0x1000) != 0 )
    v5 |= 0x100u;
  if ( (OpenFlag & 0x20) != 0 )
  {
    v5 |= 0x8000000u;
  }
  else if ( (OpenFlag & 0x10) != 0 )
  {
    v5 |= 0x10000000u;
  }
  v6 = _alloc_osfhnd();
  if ( v6 == -1 )
  {
    *_errno() = 24;
    *__doserrno() = 0;
    return -1;
  }
  v7 = CreateFileA(FileName, dwDesiredAccess, dwShareMode, &SecurityAttributes, dwCreationDisposition, v5, 0);
  v8 = v7;
  if ( v7 == (HANDLE)-1 )
    goto LABEL_51;
  FileType = GetFileType(v7);
  if ( FileType )
  {
    if ( FileType == 2 )
    {
      v20 |= 0x40u;
    }
    else if ( FileType == 3 )
    {
      v20 |= 8u;
    }
    _set_osfhnd(v6, v8);
    v12 = &dword_62030B20[v6 >> 5];
    v13 = v20 | 1;
    v14 = 36 * (v6 & 0x1F);
    v15 = (v20 & 0x48) == 0;
    lpFileName_3 = v20 & 0x48;
    *(_BYTE *)(*v12 + v14 + 4) = v20 | 1;
    if ( v15 && v13 < 0 && (OpenFlag & 2) != 0 )
    {
      dwShareMode = _lseek_lk(v6, -1, 2u);
      if ( dwShareMode == -1 )
      {
        if ( *__doserrno() != 131 )
        {
LABEL_63:
          _close(v6);
          v10 = -1;
          goto LABEL_72;
        }
      }
      else
      {
        HIBYTE(ShareFlag) = 0;
        if ( !_read_lk(v6, (char *)&ShareFlag + 3, 1u) && HIBYTE(ShareFlag) == 26 && _chsize_lk(v6, dwShareMode) == -1
          || _lseek_lk(v6, 0, 0) == -1 )
        {
          goto LABEL_63;
        }
      }
    }
    if ( !lpFileName_3 && (OpenFlag & 8) != 0 )
      *(_BYTE *)(*v12 + v14 + 4) |= 0x20u;
    v10 = v6;
    goto LABEL_72;
  }
  CloseHandle(v8);
LABEL_51:
  LastError = GetLastError();
  _dosmaperr(LastError);
  v10 = -1;
LABEL_72:
  _unlock_fhandle(v6);
  return v10;
}

/* ===== __getbuf ===== */
/* 6202008B..620200CF  68 B */
int __cdecl _getbuf(_DWORD *a1)
{
  void *v1; // eax
  int result; // eax

  ++dword_620307D0;
  v1 = malloc(0x1000u);
  a1[2] = v1;
  if ( v1 )
  {
    a1[3] |= 8u;
    a1[6] = 4096;
  }
  else
  {
    a1[3] |= 4u;
    a1[2] = a1 + 5;
    a1[6] = 2;
  }
  result = a1[2];
  a1[1] = 0;
  *a1 = result;
  return result;
}

/* ===== __isatty ===== */
/* 620200CF..620200F8  41 B */
int __cdecl _isatty(int FileHandle)
{
  if ( FileHandle < uNumber )
    return *(_BYTE *)(dword_62030B20[FileHandle >> 5] + 36 * (FileHandle & 0x1F) + 4) & 0x40;
  else
    return 0;
}

/* ===== _wctomb ===== */
/* 620200F8..62020151  89 B */
int __cdecl wctomb(char *MbCh, wchar_t WCh)
{
  int v2; // ebx
  int WCha; // [esp+18h] [ebp+Ch]

  InterlockedIncrement(&dword_62030B18);
  v2 = 0;
  if ( dword_62030B14 )
  {
    InterlockedDecrement(&dword_62030B18);
    _lock(19);
    v2 = 1;
  }
  WCha = _wctomb_lk(MbCh, WCh);
  if ( v2 )
    _unlock(19);
  else
    InterlockedDecrement(&dword_62030B18);
  return WCha;
}

/* ===== __wctomb_lk ===== */
/* 62020151..620201BA  105 B */
int __cdecl _wctomb_lk(LPSTR lpMultiByteStr, WCHAR WideCharStr)
{
  int result; // eax

  result = (int)lpMultiByteStr;
  if ( lpMultiByteStr )
  {
    if ( !dword_6203098C )
    {
      if ( WideCharStr <= 0xFFu )
      {
        *lpMultiByteStr = WideCharStr;
        return 1;
      }
      goto LABEL_7;
    }
    lpMultiByteStr = 0;
    result = WideCharToMultiByte(
               dword_6203099C,
               0x220u,
               &WideCharStr,
               1,
               (LPSTR)result,
               cbMultiByte,
               0,
               (LPBOOL)&lpMultiByteStr);
    if ( !result || lpMultiByteStr )
    {
LABEL_7:
      *_errno() = 42;
      return -1;
    }
  }
  return result;
}

/* ===== __aulldiv ===== */
/* 620201C0..62020228  104 B */
unsigned int __stdcall _aulldiv(unsigned __int64 a1, __int64 a2)
{
  unsigned __int64 v3; // rtt
  unsigned int v4; // ecx
  unsigned int v5; // ebx
  unsigned __int64 v6; // rax
  char v7; // cf
  unsigned int v8; // esi
  unsigned __int64 v9; // rax

  if ( HIDWORD(a2) )
  {
    v4 = HIDWORD(a2);
    v5 = a2;
    v6 = a1;
    do
    {
      v7 = v4 & 1;
      v4 >>= 1;
      v5 = (v5 >> 1) | (v7 << 31);
      v6 >>= 1;
    }
    while ( v4 );
    v8 = v6 / v5;
    v9 = v8 * (unsigned __int64)(unsigned int)a2;
    if ( __CFADD__(HIDWORD(a2) * v8, HIDWORD(v9)) || (HIDWORD(v9) = (a2 * (unsigned __int64)v8) >> 32, v9 > a1) )
      --v8;
    return v8;
  }
  else
  {
    LODWORD(v3) = a1;
    HIDWORD(v3) = HIDWORD(a1) % (unsigned int)a2;
    return v3 / (unsigned int)a2;
  }
}

/* ===== __aullrem ===== */
/* 62020230..620202A5  117 B */
unsigned __int64 __stdcall _aullrem(unsigned __int64 a1, __int64 a2)
{
  unsigned __int64 v2; // rtt
  unsigned int v4; // ecx
  unsigned int v5; // ebx
  unsigned __int64 v6; // rax
  bool v7; // cf
  int v8; // ecx
  unsigned __int64 v9; // rax

  if ( HIDWORD(a2) )
  {
    v4 = HIDWORD(a2);
    v5 = a2;
    v6 = a1;
    do
    {
      v7 = v4 & 1;
      v4 >>= 1;
      v5 = (v5 >> 1) | (v7 << 31);
      v6 >>= 1;
    }
    while ( v4 );
    v8 = HIDWORD(a2) * (v6 / v5);
    v9 = (unsigned int)a2 * (unsigned __int64)(unsigned int)(v6 / v5);
    v7 = __CFADD__(v8, HIDWORD(v9));
    HIDWORD(v9) += v8;
    if ( v7 || v9 > a1 )
      v9 -= a2;
    return a1 - v9;
  }
  else
  {
    LODWORD(v2) = a1;
    HIDWORD(v2) = HIDWORD(a1) % (unsigned int)a2;
    return v2 % (unsigned int)a2;
  }
}

/* ===== ___crtMessageBoxA ===== */
/* 620202A5..6202032E  137 B */
int __cdecl __crtMessageBoxA(int a1, int a2, int a3)
{
  int v3; // ebx
  HMODULE LibraryA; // eax
  HMODULE v5; // edi

  v3 = 0;
  if ( !dword_620309A8 )
  {
    LibraryA = LoadLibraryA("user32.dll");
    v5 = LibraryA;
    if ( !LibraryA )
      return 0;
    dword_620309A8 = (int (__stdcall *)(_DWORD, _DWORD, _DWORD, _DWORD))GetProcAddress(LibraryA, "MessageBoxA");
    if ( !dword_620309A8 )
      return 0;
    dword_620309AC = GetProcAddress(v5, "GetActiveWindow");
    dword_620309B0 = (int (__stdcall *)(_DWORD))GetProcAddress(v5, "GetLastActivePopup");
  }
  if ( dword_620309AC )
  {
    v3 = dword_620309AC();
    if ( v3 )
    {
      if ( dword_620309B0 )
        v3 = dword_620309B0(v3);
    }
  }
  return dword_620309A8(v3, a1, a2, a3);
}

/* ===== _strncpy ===== */
/* 62020330..6202042E  254 B */
char *__cdecl strncpy(char *Destination, const char *Source, size_t Count)
{
  size_t v3; // ecx
  size_t v4; // ebx
  const char *v5; // esi
  char *v6; // edi
  size_t v7; // ecx
  char v8; // al
  size_t v10; // ecx
  int v11; // eax
  int v12; // edx

  v3 = Count;
  if ( !Count )
    return Destination;
  v4 = Count;
  v5 = Source;
  v6 = Destination;
  if ( ((unsigned __int8)Source & 3) == 0 )
  {
    v7 = Count >> 2;
    if ( Count >> 2 )
      goto main_loop_entrance_0;
copy_tail_loop:
    while ( 1 )
    {
      v8 = *v5++;
      *v6++ = v8;
      if ( !v8 )
        break;
      if ( !--v4 )
        return Destination;
    }
    while ( --v4 )
finish_loop:
      *v6++ = v8;
    return Destination;
  }
  do
  {
    v8 = *v5++;
    *v6++ = v8;
    if ( !--v3 )
      return Destination;
    if ( !v8 )
    {
      while ( ((unsigned __int8)v6 & 3) != 0 )
      {
        *v6++ = 0;
        if ( !--v3 )
          return Destination;
      }
      v4 = v3;
      v10 = v3 >> 2;
      if ( !v10 )
        goto finish_loop;
      goto fill_dwords_with_EOS;
    }
  }
  while ( ((unsigned __int8)v5 & 3) != 0 );
  LOBYTE(v4) = v3;
  v7 = v3 >> 2;
  if ( !v7 )
  {
tail_loop_start:
    v4 &= 3u;
    if ( v4 )
      goto copy_tail_loop;
    return Destination;
  }
  while ( 1 )
  {
main_loop_entrance_0:
    v11 = (*(_DWORD *)v5 + 2130640639) ^ ~*(_DWORD *)v5;
    v12 = *(_DWORD *)v5;
    v5 += 4;
    if ( (v11 & 0x81010100) == 0 )
      goto main_loop_2;
    if ( !(_BYTE)v12 )
      break;
    if ( !BYTE1(v12) )
    {
      *(_DWORD *)v6 = (unsigned __int8)v12;
      goto fill_with_EOS_dwords;
    }
    if ( (v12 & 0xFF0000) == 0 )
    {
      *(_DWORD *)v6 = (unsigned __int16)v12;
      goto fill_with_EOS_dwords;
    }
    if ( (v12 & 0xFF000000) == 0 )
    {
      *(_DWORD *)v6 = v12;
      goto fill_with_EOS_dwords;
    }
main_loop_2:
    *(_DWORD *)v6 = v12;
    v6 += 4;
    if ( !--v7 )
      goto tail_loop_start;
  }
  *(_DWORD *)v6 = 0;
fill_with_EOS_dwords:
  v6 += 4;
  v8 = 0;
  v10 = v7 - 1;
  if ( v10 )
  {
fill_dwords_with_EOS:
    v8 = 0;
    do
    {
      *(_DWORD *)v6 = 0;
      v6 += 4;
      --v10;
    }
    while ( v10 );
  }
  v4 &= 3u;
  if ( v4 )
    goto finish_loop;
  return Destination;
}

/* ===== _signal ===== */
/* 6202042E..620205B0  386 B */
_crt_signal_t __cdecl signal(int Signal, _crt_signal_t Function)
{
  _DWORD *v2; // esi
  void *v3; // eax
  unsigned int v4; // eax
  void (__cdecl *v5)(int); // edi
  DWORD LastError; // esi

  if ( Function == (_crt_signal_t)4 || Function == (_crt_signal_t)3 )
    goto LABEL_28;
  if ( Signal == 2 || Signal == 21 || Signal == 22 || Signal == 15 )
  {
    _lock(1);
    if ( (Signal == 2 || Signal == 21) && !dword_620309C4 )
    {
      if ( !SetConsoleCtrlHandler(ctrlevent_capture, 1) )
      {
        LastError = GetLastError();
        *__doserrno() = LastError;
        _unlock(1);
        goto LABEL_28;
      }
      dword_620309C4 = 1;
    }
    switch ( Signal )
    {
      case 2:
        v5 = (void (__cdecl *)(int))dword_620309B4;
        dword_620309B4 = (int)Function;
        break;
      case 15:
        v5 = (void (__cdecl *)(int))dword_620309C0;
        dword_620309C0 = (int)Function;
        break;
      case 21:
        v5 = (void (__cdecl *)(int))dword_620309B8;
        dword_620309B8 = (int)Function;
        break;
      default:
        v5 = (void (__cdecl *)(int))dword_620309BC;
        dword_620309BC = (int)Function;
        break;
    }
    _unlock(1);
    return v5;
  }
  if ( Signal != 8 && Signal != 4 && Signal != 11 )
    goto LABEL_28;
  v2 = _getptd();
  if ( (int *)v2[20] == dword_6202F6A0 )
  {
    v3 = malloc(Size);
    v2[20] = v3;
    if ( !v3 )
    {
LABEL_28:
      *_errno() = 22;
      return (_crt_signal_t)-1;
    }
    memcpy_0(v3, dword_6202F6A0, Size);
  }
  v4 = siglookup(Signal, v2[20]);
  if ( !v4 )
    goto LABEL_28;
  v5 = *(void (__cdecl **)(int))(v4 + 8);
  do
  {
    if ( *(_DWORD *)(v4 + 4) != Signal )
      break;
    *(_DWORD *)(v4 + 8) = Function;
    v4 += 12;
  }
  while ( v4 < v2[20] + 12 * dword_6202F724 );
  return v5;
}

/* ===== _ctrlevent_capture@4 ===== */
/* 620205B0..62020612  98 B */
BOOL __stdcall ctrlevent_capture(DWORD CtrlType)
{
  void (__cdecl *v1)(int); // esi
  int *v2; // eax
  int v3; // edi
  int v5; // [esp-4h] [ebp-10h]

  _lock(1);
  if ( CtrlType )
  {
    v1 = (void (__cdecl *)(int))dword_620309B8;
    v2 = &dword_620309B8;
    v5 = 21;
  }
  else
  {
    v1 = (void (__cdecl *)(int))dword_620309B4;
    v2 = &dword_620309B4;
    v5 = 2;
  }
  v3 = v5;
  if ( v1 )
  {
    if ( v1 == (void (__cdecl *)(int))1 )
    {
      _unlock(1);
    }
    else
    {
      *v2 = 0;
      _unlock(1);
      v1(v3);
    }
    return 1;
  }
  else
  {
    _unlock(1);
    return 0;
  }
}

/* ===== _raise ===== */
/* 62020612..62020794  386 B */
int __cdecl raise(int Signal)
{
  void (__cdecl *v2)(_DWORD); // ebx
  int *v3; // edi
  _DWORD *v4; // esi
  int v5; // edx
  int v6; // ecx
  int v7; // eax
  int v8; // [esp+Ch] [ebp-Ch]
  int v9; // [esp+10h] [ebp-8h]
  int v10; // [esp+14h] [ebp-4h]

  v10 = 0;
  switch ( Signal )
  {
    case 2:
      v2 = (void (__cdecl *)(_DWORD))dword_620309B4;
      v3 = &dword_620309B4;
      break;
    case 4:
    case 8:
    case 11:
      v4 = _getptd();
      v3 = (int *)(siglookup(Signal, v4[20]) + 8);
      v2 = (void (__cdecl *)(_DWORD))*v3;
      goto LABEL_15;
    case 15:
      v2 = (void (__cdecl *)(_DWORD))dword_620309C0;
      v3 = &dword_620309C0;
      break;
    case 21:
      v2 = (void (__cdecl *)(_DWORD))dword_620309B8;
      v3 = &dword_620309B8;
      break;
    case 22:
      v2 = (void (__cdecl *)(_DWORD))dword_620309BC;
      v3 = &dword_620309BC;
      break;
    default:
      return -1;
  }
  v10 = 1;
  _lock(1);
  v4 = (_DWORD *)Signal;
LABEL_15:
  if ( v2 != (void (__cdecl *)(_DWORD))1 )
  {
    if ( !v2 )
    {
      if ( v10 )
        _unlock(1);
      _exit(3);
    }
    if ( Signal == 8 || Signal == 11 || Signal == 4 )
    {
      v9 = v4[21];
      v4[21] = 0;
      if ( Signal != 8 )
        goto LABEL_32;
      v5 = v4[22];
      v4[22] = 140;
      v8 = v5;
    }
    if ( Signal == 8 )
    {
      v6 = dword_6202F718;
      if ( dword_6202F718 < dword_6202F718 + dword_6202F71C )
      {
        v7 = 12 * dword_6202F718;
        do
        {
          v7 += 12;
          *(_DWORD *)(v4[20] + v7 - 4) = 0;
          ++v6;
        }
        while ( v6 < dword_6202F718 + dword_6202F71C );
      }
LABEL_33:
      if ( v10 )
        _unlock(1);
      if ( Signal == 8 )
      {
        ((void (__cdecl *)(int, _DWORD))v2)(8, v4[22]);
      }
      else
      {
        v2(Signal);
        if ( Signal != 11 && Signal != 4 )
          return 0;
      }
      v4[21] = v9;
      if ( Signal == 8 )
        v4[22] = v8;
      return 0;
    }
LABEL_32:
    *v3 = 0;
    goto LABEL_33;
  }
  if ( v10 )
    _unlock(1);
  return 0;
}

/* ===== _siglookup ===== */
/* 62020794..620207D1  61 B */
unsigned int __cdecl siglookup(int a1, unsigned int a2)
{
  unsigned int result; // eax

  result = a2;
  if ( *(_DWORD *)(a2 + 4) != a1 )
  {
    do
      result += 12;
    while ( result < a2 + 12 * dword_6202F724 && *(_DWORD *)(result + 4) != a1 );
  }
  if ( result >= a2 + 12 * dword_6202F724 || *(_DWORD *)(result + 4) != a1 )
    return 0;
  return result;
}

/* ===== ___pxcptinfoptrs ===== */
/* 620207DA..620207E3  9 B */
void **__cdecl __pxcptinfoptrs()
{
  return (void **)(_getptd() + 21);
}

/* ===== ___init_time ===== */
/* 620207E3..62020874  145 B */
int __init_time()
{
  int v0; // eax
  void *v1; // esi

  if ( dword_62030998 )
  {
    v0 = sub_62018578(1, 172);
    v1 = (void *)v0;
    if ( !v0 )
      return 1;
    if ( _get_lc_time(v0) )
    {
      _free_lc_time(v1);
      sub_62017455(v1);
      return 1;
    }
    Src = v1;
    _free_lc_time(dword_620309C8);
    sub_62017455(dword_620309C8);
    dword_620309C8 = v1;
  }
  else
  {
    Src = off_62030110;
    _free_lc_time(dword_620309C8);
    sub_62017455(dword_620309C8);
    dword_620309C8 = 0;
  }
  return 0;
}

/* ===== __get_lc_time ===== */
/* 62020874..62020BC2  846 B */
int __cdecl _get_lc_time(int a1)
{
  int v2; // edi
  int v3; // edi
  int v4; // edi
  int v5; // edi
  int v6; // edi
  int v7; // edi
  int v8; // edi
  int v9; // edi
  int v10; // edi
  int v11; // edi
  int v12; // edi
  int v13; // edi
  int v14; // edi
  int v15; // edi
  int v16; // edi
  int v17; // edi
  int v18; // edi
  int v19; // edi
  int v20; // edi
  int v21; // edi
  int v22; // edi
  int v23; // edi
  int v24; // edi
  int v25; // edi
  int v26; // edi
  int v27; // edi
  int v28; // edi
  int v29; // edi
  int v30; // edi
  int v31; // edi
  int v32; // edi
  int v33; // edi
  int v34; // edi
  int v35; // edi
  int v36; // edi
  int v37; // edi
  int v38; // edi
  int v39; // edi
  int v40; // edi
  int v41; // edi
  int v42; // edi
  int v43; // edi
  LCID v44; // [esp+4h] [ebp-8h]
  LCID Locale; // [esp+8h] [ebp-4h]

  Locale = (unsigned __int16)word_62030A02;
  v44 = (unsigned __int16)word_62030A04;
  if ( !a1 )
    return -1;
  v2 = __getlocaleinfo(1, (unsigned __int16)word_62030A02, 0x31u, a1 + 4);
  v3 = __getlocaleinfo(1, Locale, 0x32u, a1 + 8) | v2;
  v4 = __getlocaleinfo(1, Locale, 0x33u, a1 + 12) | v3;
  v5 = __getlocaleinfo(1, Locale, 0x34u, a1 + 16) | v4;
  v6 = __getlocaleinfo(1, Locale, 0x35u, a1 + 20) | v5;
  v7 = __getlocaleinfo(1, Locale, 0x36u, a1 + 24) | v6;
  v8 = __getlocaleinfo(1, Locale, 0x37u, a1) | v7;
  v9 = __getlocaleinfo(1, Locale, 0x2Au, a1 + 32) | v8;
  v10 = __getlocaleinfo(1, Locale, 0x2Bu, a1 + 36) | v9;
  v11 = __getlocaleinfo(1, Locale, 0x2Cu, a1 + 40) | v10;
  v12 = __getlocaleinfo(1, Locale, 0x2Du, a1 + 44) | v11;
  v13 = __getlocaleinfo(1, Locale, 0x2Eu, a1 + 48) | v12;
  v14 = __getlocaleinfo(1, Locale, 0x2Fu, a1 + 52) | v13;
  v15 = __getlocaleinfo(1, Locale, 0x30u, a1 + 28) | v14;
  v16 = __getlocaleinfo(1, Locale, 0x44u, a1 + 56) | v15;
  v17 = __getlocaleinfo(1, Locale, 0x45u, a1 + 60) | v16;
  v18 = __getlocaleinfo(1, Locale, 0x46u, a1 + 64) | v17;
  v19 = __getlocaleinfo(1, Locale, 0x47u, a1 + 68) | v18;
  v20 = __getlocaleinfo(1, Locale, 0x48u, a1 + 72) | v19;
  v21 = __getlocaleinfo(1, Locale, 0x49u, a1 + 76) | v20;
  v22 = __getlocaleinfo(1, Locale, 0x4Au, a1 + 80) | v21;
  v23 = __getlocaleinfo(1, Locale, 0x4Bu, a1 + 84) | v22;
  v24 = __getlocaleinfo(1, Locale, 0x4Cu, a1 + 88) | v23;
  v25 = __getlocaleinfo(1, Locale, 0x4Du, a1 + 92) | v24;
  v26 = __getlocaleinfo(1, Locale, 0x4Eu, a1 + 96) | v25;
  v27 = __getlocaleinfo(1, Locale, 0x4Fu, a1 + 100) | v26;
  v28 = __getlocaleinfo(1, Locale, 0x38u, a1 + 104) | v27;
  v29 = __getlocaleinfo(1, Locale, 0x39u, a1 + 108) | v28;
  v30 = __getlocaleinfo(1, Locale, 0x3Au, a1 + 112) | v29;
  v31 = __getlocaleinfo(1, Locale, 0x3Bu, a1 + 116) | v30;
  v32 = __getlocaleinfo(1, Locale, 0x3Cu, a1 + 120) | v31;
  v33 = __getlocaleinfo(1, Locale, 0x3Du, a1 + 124) | v32;
  v34 = __getlocaleinfo(1, Locale, 0x3Eu, a1 + 128) | v33;
  v35 = __getlocaleinfo(1, Locale, 0x3Fu, a1 + 132) | v34;
  v36 = __getlocaleinfo(1, Locale, 0x40u, a1 + 136) | v35;
  v37 = __getlocaleinfo(1, Locale, 0x41u, a1 + 140) | v36;
  v38 = __getlocaleinfo(1, Locale, 0x42u, a1 + 144) | v37;
  v39 = __getlocaleinfo(1, Locale, 0x43u, a1 + 148) | v38;
  v40 = __getlocaleinfo(1, Locale, 0x28u, a1 + 152) | v39;
  v41 = __getlocaleinfo(1, Locale, 0x29u, a1 + 156) | v40;
  v42 = __getlocaleinfo(1, v44, 0x1Fu, a1 + 160) | v41;
  v43 = __getlocaleinfo(1, v44, 0x20u, a1 + 164) | v42;
  return v43 | __getlocaleinfo(1, v44, 0x1003u, a1 + 168);
}

/* ===== __free_lc_time ===== */
/* 62020BC2..62020D52  400 B */
void __cdecl _free_lc_time(LPVOID *a1)
{
  if ( a1 )
  {
    sub_62017455(a1[1]);
    sub_62017455(a1[2]);
    sub_62017455(a1[3]);
    sub_62017455(a1[4]);
    sub_62017455(a1[5]);
    sub_62017455(a1[6]);
    sub_62017455(*a1);
    sub_62017455(a1[8]);
    sub_62017455(a1[9]);
    sub_62017455(a1[10]);
    sub_62017455(a1[11]);
    sub_62017455(a1[12]);
    sub_62017455(a1[13]);
    sub_62017455(a1[7]);
    sub_62017455(a1[14]);
    sub_62017455(a1[15]);
    sub_62017455(a1[16]);
    sub_62017455(a1[17]);
    sub_62017455(a1[18]);
    sub_62017455(a1[19]);
    sub_62017455(a1[20]);
    sub_62017455(a1[21]);
    sub_62017455(a1[22]);
    sub_62017455(a1[23]);
    sub_62017455(a1[24]);
    sub_62017455(a1[25]);
    sub_62017455(a1[26]);
    sub_62017455(a1[27]);
    sub_62017455(a1[28]);
    sub_62017455(a1[29]);
    sub_62017455(a1[30]);
    sub_62017455(a1[31]);
    sub_62017455(a1[32]);
    sub_62017455(a1[33]);
    sub_62017455(a1[34]);
    sub_62017455(a1[35]);
    sub_62017455(a1[36]);
    sub_62017455(a1[37]);
    sub_62017455(a1[38]);
    sub_62017455(a1[39]);
    sub_62017455(a1[40]);
    sub_62017455(a1[41]);
    sub_62017455(a1[42]);
  }
}

/* ===== ___init_numeric ===== */
/* 62020D52..62020F27  469 B */
int __init_numeric()
{
  LCID v0; // edi
  int v1; // esi
  int v2; // esi
  int v3; // esi
  char v5; // al
  int *v6; // eax
  int *v7; // eax
  char v8; // al

  v0 = (unsigned __int16)word_620309FE;
  if ( dword_62030994 )
  {
    v1 = __getlocaleinfo(1, (unsigned __int16)word_620309FE, 0xEu, (int)&dword_620309CC);
    v2 = __getlocaleinfo(1, v0, 0xFu, (int)&dword_620309D0) | v1;
    v3 = __getlocaleinfo(1, v0, 0x10u, (int)&dword_620309D4) | v2;
    fix_grouping(dword_620309D4);
    if ( v3 )
    {
      sub_62017455(dword_620309CC);
      sub_62017455(dword_620309D0);
      sub_62017455(dword_620309D4);
      dword_620309CC = 0;
      dword_620309D0 = 0;
      dword_620309D4 = 0;
      return -1;
    }
    if ( *off_620301F8 != (int (*)[2])dword_620301C0 )
    {
      sub_62017455(*off_620301F8);
      sub_62017455(off_620301F8[1]);
      sub_62017455(off_620301F8[2]);
    }
    *off_620301F8 = (int (*)[2])dword_620309CC;
    off_620301F8[1] = (int (*)[2])dword_620309D0;
    off_620301F8[2] = (int (*)[2])dword_620309D4;
    v5 = *(_BYTE *)*off_620301F8;
    dword_6202D4A8 = 1;
    byte_6202D4A4 = v5;
  }
  else
  {
    sub_62017455(dword_620309CC);
    sub_62017455(dword_620309D0);
    sub_62017455(dword_620309D4);
    dword_620309CC = 0;
    dword_620309D0 = 0;
    dword_620309D4 = 0;
    *off_620301F8 = (int (*)[2])malloc(2u);
    if ( !*off_620301F8 )
      return -1;
    strcpy((char *)*off_620301F8, ".");
    off_620301F8[1] = (int (*)[2])malloc(2u);
    v6 = (int *)off_620301F8[1];
    if ( !v6 )
      return -1;
    *(_BYTE *)v6 = 0;
    off_620301F8[2] = (int (*)[2])malloc(2u);
    v7 = (int *)off_620301F8[2];
    if ( !v7 )
      return -1;
    *(_BYTE *)v7 = 0;
    v8 = *(_BYTE *)*off_620301F8;
    dword_6202D4A8 = 1;
    byte_6202D4A4 = v8;
  }
  return 0;
}

/* ===== _fix_grouping ===== */
/* 62020F27..62020F5E  55 B */
char __cdecl fix_grouping(char *a1)
{
  char *v1; // ecx
  char result; // al
  char *v3; // eax

  v1 = a1;
  for ( result = *a1; *v1; result = *v1 )
  {
    if ( result < 48 || result > 57 )
    {
      if ( result == 59 )
      {
        v3 = v1;
        do
        {
          *v3 = v3[1];
          ++v3;
        }
        while ( *v3 );
        continue;
      }
    }
    else
    {
      *v1 = result - 48;
    }
    ++v1;
  }
  return result;
}

/* ===== ___init_monetary ===== */
/* 62020F5E..62021029  203 B */
int __init_monetary()
{
  int v0; // eax
  _DWORD *v1; // esi

  if ( dword_62030990 )
  {
    v0 = sub_62018578(1, 48);
    v1 = (_DWORD *)v0;
    if ( !v0 )
      return 1;
    if ( _get_lc_lconv(v0) )
    {
      _free_lc_lconv(v1);
      sub_62017455(v1);
      return 1;
    }
    *v1 = *off_620301F8;
    v1[1] = off_620301F8[1];
    v1[2] = off_620301F8[2];
    off_620301F8 = (int (**)[2])v1;
    _free_lc_lconv(dword_620309D8);
    sub_62017455(dword_620309D8);
    dword_620309D8 = v1;
  }
  else
  {
    off_620301C8 = *off_620301F8;
    off_620301CC[0] = (int *)off_620301F8[1];
    off_620301D0[0] = (int *)off_620301F8[2];
    off_620301F8 = &off_620301C8;
    _free_lc_lconv(dword_620309D8);
    sub_62017455(dword_620309D8);
    dword_620309D8 = 0;
  }
  return 0;
}

/* ===== __get_lc_lconv ===== */
/* 62021029..6202114B  290 B */
int __cdecl _get_lc_lconv(int a1)
{
  LCID v1; // edi
  int v3; // ebx
  int v4; // ebx
  int v5; // ebx
  int v6; // ebx
  int v7; // ebx
  int v8; // ebx
  int v9; // ebx
  int v10; // ebx
  int v11; // ebx
  int v12; // ebx
  int v13; // ebx
  int v14; // ebx
  int v15; // ebx
  int v16; // ebx

  v1 = (unsigned __int16)word_620309F8;
  if ( !a1 )
    return -1;
  v3 = __getlocaleinfo(1, (unsigned __int16)word_620309F8, 0x15u, a1 + 12);
  v4 = __getlocaleinfo(1, v1, 0x14u, a1 + 16) | v3;
  v5 = __getlocaleinfo(1, v1, 0x16u, a1 + 20) | v4;
  v6 = __getlocaleinfo(1, v1, 0x17u, a1 + 24) | v5;
  v7 = __getlocaleinfo(1, v1, 0x18u, a1 + 28) | v6;
  fix_grouping_0(*(_DWORD *)(a1 + 28));
  v8 = __getlocaleinfo(1, v1, 0x50u, a1 + 32) | v7;
  v9 = __getlocaleinfo(1, v1, 0x51u, a1 + 36) | v8;
  v10 = __getlocaleinfo(0, v1, 0x1Au, a1 + 40) | v9;
  v11 = __getlocaleinfo(0, v1, 0x19u, a1 + 41) | v10;
  v12 = __getlocaleinfo(0, v1, 0x54u, a1 + 42) | v11;
  v13 = __getlocaleinfo(0, v1, 0x55u, a1 + 43) | v12;
  v14 = __getlocaleinfo(0, v1, 0x56u, a1 + 44) | v13;
  v15 = __getlocaleinfo(0, v1, 0x57u, a1 + 45) | v14;
  v16 = __getlocaleinfo(0, v1, 0x52u, a1 + 46) | v15;
  return v16 | __getlocaleinfo(0, v1, 0x53u, a1 + 47);
}

/* ===== _fix_grouping_0 ===== */
/* 6202114B..62021182  55 B */
char __cdecl fix_grouping_0(char *a1)
{
  char *v1; // ecx
  char result; // al
  char *v3; // eax

  v1 = a1;
  for ( result = *a1; *v1; result = *v1 )
  {
    if ( result < 48 || result > 57 )
    {
      if ( result == 59 )
      {
        v3 = v1;
        do
        {
          *v3 = v3[1];
          ++v3;
        }
        while ( *v3 );
        continue;
      }
    }
    else
    {
      *v1 = result - 48;
    }
    ++v1;
  }
  return result;
}

/* ===== __free_lc_lconv ===== */
/* 62021182..620211D0  78 B */
void __cdecl _free_lc_lconv(LPVOID *a1)
{
  if ( a1 )
  {
    if ( a1[3] != &dword_62030A38 )
    {
      sub_62017455(a1[3]);
      sub_62017455(a1[4]);
      sub_62017455(a1[5]);
      sub_62017455(a1[6]);
      sub_62017455(a1[7]);
      sub_62017455(a1[8]);
      sub_62017455(a1[9]);
    }
  }
}

/* ===== ___init_ctype ===== */
/* 620211D0..62021415  581 B */
int __init_ctype()
{
  int v0; // ebx
  WORD *v1; // edi
  const WCHAR *v2; // eax
  int i; // eax
  BYTE *v4; // eax
  int j; // edx
  int v6; // ecx
  WCHAR *v7; // ecx
  int k; // eax
  char *v9; // edi
  BYTE *v10; // eax
  int v11; // esi
  _WORD *v12; // ecx
  struct _cpinfo CPInfo; // [esp+4h] [ebp-24h] BYREF
  LPVOID lpMem; // [esp+18h] [ebp-10h]
  LPVOID v16; // [esp+1Ch] [ebp-Ch]
  LPCWCH v17; // [esp+20h] [ebp-8h]
  LPCSTR lpSrcStr; // [esp+24h] [ebp-4h]

  v0 = 0;
  lpSrcStr = 0;
  v17 = 0;
  if ( dword_6203098C )
  {
    if ( !dword_6203099C && __getlocaleinfo(0, (unsigned __int16)word_620309F0, 0x1004u, (int)&dword_6203099C) )
      goto LABEL_38;
    v1 = (WORD *)malloc(0x202u);
    lpMem = v1;
    v16 = malloc(0x202u);
    lpSrcStr = (LPCSTR)malloc(0x101u);
    v2 = (const WCHAR *)malloc(0x202u);
    v17 = v2;
    if ( !v1 )
      goto LABEL_38;
    if ( !v16 )
      goto LABEL_38;
    if ( !lpSrcStr )
      goto LABEL_38;
    if ( !v2 )
      goto LABEL_38;
    for ( i = 0; i < 256; ++i )
      lpSrcStr[i] = i;
    if ( !GetCPInfo(dword_6203099C, &CPInfo) || CPInfo.MaxCharSize > 2 )
      goto LABEL_38;
    cbMultiByte = LOWORD(CPInfo.MaxCharSize);
    if ( LOWORD(CPInfo.MaxCharSize) > 1u && CPInfo.LeadByte[0] )
    {
      v4 = &CPInfo.LeadByte[1];
      do
      {
        LOBYTE(j) = *v4;
        if ( !*v4 )
          break;
        v6 = *(v4 - 1);
        for ( j = (unsigned __int8)j; v6 <= j; j = *v4 )
          lpSrcStr[v6++] = 0;
        v4 += 2;
      }
      while ( *(v4 - 1) );
    }
    if ( !__crtGetStringTypeA(1u, lpSrcStr, 256, v1 + 1, 0, 0, 0) )
      goto LABEL_38;
    v7 = (WCHAR *)v17;
    *v1 = 0;
    for ( k = 0; k < 256; ++k )
      *v7++ = k;
    v9 = (char *)v16 + 2;
    if ( __crtGetStringTypeW(1u, v17, 256, (LPWORD)v16 + 1, 0, 0) )
    {
      *(_WORD *)v16 = 0;
      if ( cbMultiByte > 1 && CPInfo.LeadByte[0] )
      {
        v10 = &CPInfo.LeadByte[1];
        do
        {
          if ( !*v10 )
            break;
          v11 = *(v10 - 1);
          if ( v11 <= *v10 )
          {
            v12 = (char *)lpMem + 2 * v11 + 2;
            do
            {
              *v12 = 0x8000;
              ++v11;
              ++v12;
            }
            while ( v11 <= *v10 );
          }
          v10 += 2;
        }
        while ( *(v10 - 1) );
      }
      off_6202D298 = v9;
      off_6202D294 = (char *)lpMem + 2;
      if ( dword_620309DC )
        sub_62017455(dword_620309DC);
      dword_620309DC = lpMem;
      if ( dword_620309E0 )
        sub_62017455(dword_620309E0);
      dword_620309E0 = v16;
    }
    else
    {
LABEL_38:
      sub_62017455(lpMem);
      sub_62017455(v16);
      v0 = 1;
    }
    sub_62017455((LPVOID)lpSrcStr);
    sub_62017455((LPVOID)v17);
    return v0;
  }
  else
  {
    off_6202D294 = &_ctype[1];
    off_6202D298 = &_ctype[1];
    sub_62017455(dword_620309DC);
    sub_62017455(dword_620309E0);
    dword_620309DC = 0;
    dword_620309E0 = 0;
    return 0;
  }
}

/* ===== sub_62021415 ===== */
/* 62021415..62021418  3 B */
int sub_62021415()
{
  return 0;
}

/* ===== _strcspn ===== */
/* 62021420..6202145E  62 B */
size_t __cdecl strcspn(const char *Str, const char *Control)
{
  unsigned int v2; // eax
  size_t v5; // ecx
  signed __int32 v7[9]; // [esp+0h] [ebp-24h] BYREF

  v2 = 0;
  memset(v7, 0, 32);
  while ( 1 )
  {
    LOBYTE(v2) = *Control;
    if ( !*Control )
      break;
    ++Control;
    _bittestandset(v7, v2);
  }
  v5 = -1;
  do
  {
    ++v5;
    LOBYTE(v2) = *Str;
    if ( !*Str )
      break;
    ++Str;
  }
  while ( !_bittest(v7, v2) );
  return v5;
}

/* ===== _strpbrk ===== */
/* 62021460..6202149A  58 B */
char *__cdecl strpbrk(const char *Str, const char *Control)
{
  char *result; // eax
  signed __int32 v5[9]; // [esp+0h] [ebp-24h] BYREF

  result = 0;
  memset(v5, 0, 32);
  while ( 1 )
  {
    LOBYTE(result) = *Control;
    if ( !*Control )
      break;
    ++Control;
    _bittestandset(v5, (unsigned int)result);
  }
  while ( 1 )
  {
    LOBYTE(result) = *Str;
    if ( !*Str )
      break;
    ++Str;
    if ( _bittest(v5, (unsigned int)result) )
      return (char *)(Str - 1);
  }
  return result;
}

/* ===== ___get_qualified_locale ===== */
/* 6202149A..62021617  381 B */
int __cdecl __get_qualified_locale(char *a1, _WORD *a2, int a3)
{
  char *v3; // eax
  int v4; // edi

  if ( !dword_62030A28 )
  {
    if ( IsThisWindowsNT() )
      dword_62030A28 = (int (__stdcall *)(_DWORD, _DWORD, _DWORD, _DWORD))GetLocaleInfoA;
    else
      dword_62030A28 = (int (__stdcall *)(_DWORD, _DWORD, _DWORD, _DWORD))crtGetLocaleInfoA;
  }
  if ( !a1 )
    goto LABEL_20;
  dword_62030A18 = a1;
  if ( *a1 )
    TranslateName(&off_6202FF00, 64, &dword_62030A18);
  v3 = a1 + 64;
  dword_62030A1C = a1 + 64;
  if ( a1 != (char *)-64 && *v3 )
  {
    TranslateName(&off_6202FE48, 22, &dword_62030A1C);
    v3 = dword_62030A1C;
  }
  dword_62030A20 = 0;
  if ( !dword_62030A18 || !*dword_62030A18 )
  {
    if ( v3 && *v3 )
    {
      GetLcidFromCountry();
      goto LABEL_21;
    }
LABEL_20:
    GetLcidFromDefault();
    goto LABEL_21;
  }
  if ( v3 && *v3 )
    GetLcidFromLangCountry();
  else
    GetLcidFromLanguage();
LABEL_21:
  if ( dword_62030A20 )
  {
    v4 = ProcessCodePage(a1 + 128);
    if ( v4 )
    {
      if ( IsValidCodePage((unsigned __int16)v4) && IsValidLocale(Locale, 1u) )
      {
        if ( a2 )
        {
          *a2 = Locale;
          a2[1] = dword_62030A24;
          a2[2] = v4;
        }
        if ( !a3 )
          return 1;
        if ( dword_62030A28(Locale, 4097, a3, 64) && dword_62030A28(dword_62030A24, 4098, a3 + 64, 64) )
        {
          _itoa(v4, (char *)(a3 + 128), 10);
          return 1;
        }
      }
    }
  }
  return 0;
}

/* ===== _TranslateName ===== */
/* 62021617..6202166F  88 B */
int __cdecl TranslateName(int a1, int a2, const char **a3)
{
  int v3; // ebx
  int result; // eax
  int v5; // esi

  v3 = 0;
  result = 1;
  while ( v3 <= a2 )
  {
    if ( !result )
      break;
    v5 = (v3 + a2) / 2;
    result = _strcmpi(*a3, *(const char **)(a1 + 8 * v5));
    if ( result )
    {
      if ( result >= 0 )
        v3 = v5 + 1;
      else
        a2 = v5 - 1;
    }
    else
    {
      *a3 = (const char *)(a1 + 8 * v5 + 4);
    }
  }
  return result;
}

/* ===== _GetLcidFromLangCountry ===== */
/* 6202166F..620216F6  135 B */
int GetLcidFromLangCountry()
{
  size_t v0; // eax
  int result; // eax

  dword_62030A14 = strlen(dword_62030A18) == 3;
  v0 = strlen(dword_62030A1C);
  Locale = 0;
  dword_62030A0C = v0 == 3;
  if ( dword_62030A14 )
    MaxCount = 2;
  else
    MaxCount = GetPrimaryLen(dword_62030A18);
  EnumSystemLocalesA(LangCountryEnumProc, 1u);
  result = dword_62030A20;
  if ( (dword_62030A20 & 0x100) == 0 || (dword_62030A20 & 0x200) == 0 || (dword_62030A20 & 7) == 0 )
    dword_62030A20 = 0;
  return result;
}

/* ===== _LangCountryEnumProc@4 ===== */
/* 620216F6..620218FA  516 B */
BOOL __stdcall LangCountryEnumProc(LPSTR a1)
{
  int v1; // esi
  int v2; // eax
  int v4; // eax
  char String2[120]; // [esp+Ch] [ebp-78h] BYREF

  v1 = LcidFromHexString(a1);
  v2 = -(dword_62030A0C != 0);
  LOWORD(v2) = v2 & 0xF005;
  if ( !dword_62030A28(v1, v2 + 4098, String2, 120) )
    goto LABEL_17;
  if ( !_strcmpi(dword_62030A1C, String2) )
  {
    if ( !dword_62030A28(v1, dword_62030A14 != 0 ? 3 : 4097, String2, 120) )
    {
LABEL_17:
      dword_62030A20 = 0;
      return 1;
    }
    if ( !_strcmpi(dword_62030A18, String2) )
    {
      LOWORD(dword_62030A20) = dword_62030A20 | 0x304;
      dword_62030A24 = v1;
LABEL_6:
      Locale = v1;
      goto LABEL_15;
    }
    if ( (dword_62030A20 & 2) == 0 )
    {
      if ( MaxCount && !_strnicmp(dword_62030A18, String2, MaxCount) )
      {
        dword_62030A20 |= 2u;
        dword_62030A24 = v1;
        if ( strlen(dword_62030A18) == MaxCount )
          goto LABEL_6;
      }
      else if ( (dword_62030A20 & 1) == 0 && TestDefaultCountry(v1) )
      {
        dword_62030A20 |= 1u;
        dword_62030A24 = v1;
      }
    }
  }
LABEL_15:
  if ( (dword_62030A20 & 0x300) != 0x300 )
  {
    if ( !dword_62030A28(v1, dword_62030A14 != 0 ? 3 : 4097, String2, 120) )
      goto LABEL_17;
    if ( _strcmpi(dword_62030A18, String2) )
    {
      if ( dword_62030A14 || !MaxCount || _strnicmp(dword_62030A18, String2, MaxCount) )
        return ((unsigned int)~dword_62030A20 >> 2) & 1;
      v4 = TestDefaultLanguage(v1, 0);
    }
    else
    {
      BYTE1(dword_62030A20) |= 2u;
      if ( dword_62030A14 || !MaxCount || strlen(dword_62030A18) != MaxCount )
        goto LABEL_28;
      v4 = TestDefaultLanguage(v1, 1);
    }
    if ( v4 )
    {
LABEL_28:
      BYTE1(dword_62030A20) |= 1u;
      if ( !Locale )
        Locale = v1;
    }
  }
  return ((unsigned int)~dword_62030A20 >> 2) & 1;
}

/* ===== _GetLcidFromLanguage ===== */
/* 620218FA..62021950  86 B */
BOOL GetLcidFromLanguage()
{
  size_t v0; // eax
  BOOL result; // eax

  v0 = strlen(dword_62030A18);
  dword_62030A14 = v0 == 3;
  if ( v0 == 3 )
    MaxCount = 2;
  else
    MaxCount = GetPrimaryLen(dword_62030A18);
  result = EnumSystemLocalesA(LanguageEnumProc, 1u);
  if ( (dword_62030A20 & 4) == 0 )
    dword_62030A20 = 0;
  return result;
}

/* ===== _LanguageEnumProc@4 ===== */
/* 62021950..62021A0D  189 B */
BOOL __stdcall LanguageEnumProc(LPSTR a1)
{
  int v1; // esi
  int v2; // eax
  int v4; // eax
  char String2[120]; // [esp+4h] [ebp-78h] BYREF

  v1 = LcidFromHexString(a1);
  v2 = -(dword_62030A14 != 0);
  LOWORD(v2) = v2 & 0xF002;
  if ( !dword_62030A28(v1, v2 + 4097, String2, 120) )
  {
    dword_62030A20 = 0;
    return 1;
  }
  if ( _strcmpi(dword_62030A18, String2) )
  {
    if ( dword_62030A14 || !MaxCount || _strnicmp(dword_62030A18, String2, MaxCount) )
      return ((unsigned int)~dword_62030A20 >> 2) & 1;
    v4 = TestDefaultLanguage(v1, 0);
  }
  else
  {
    if ( dword_62030A14 )
    {
LABEL_11:
      dword_62030A20 |= 4u;
      dword_62030A24 = v1;
      Locale = v1;
      return ((unsigned int)~dword_62030A20 >> 2) & 1;
    }
    v4 = TestDefaultLanguage(v1, 1);
  }
  if ( v4 )
    goto LABEL_11;
  return ((unsigned int)~dword_62030A20 >> 2) & 1;
}

/* ===== _GetLcidFromCountry ===== */
/* 62021A0D..62021A44  55 B */
BOOL GetLcidFromCountry()
{
  BOOL result; // eax

  dword_62030A0C = strlen(dword_62030A1C) == 3;
  result = EnumSystemLocalesA(CountryEnumProc, 1u);
  if ( (dword_62030A20 & 4) == 0 )
    dword_62030A20 = 0;
  return result;
}

/* ===== _CountryEnumProc@4 ===== */
/* 62021A44..62021ACA  134 B */
unsigned int __stdcall CountryEnumProc(LPSTR a1)
{
  int v1; // esi
  int v2; // eax
  char String2[120]; // [esp+4h] [ebp-78h] BYREF

  v1 = LcidFromHexString(a1);
  v2 = -(dword_62030A0C != 0);
  LOWORD(v2) = v2 & 0xF005;
  if ( dword_62030A28(v1, v2 + 4098, String2, 120) )
  {
    if ( !_strcmpi(dword_62030A1C, String2) )
    {
      if ( TestDefaultCountry(v1) )
      {
        dword_62030A20 |= 4u;
        dword_62030A24 = v1;
        Locale = v1;
      }
    }
    return ((unsigned int)~dword_62030A20 >> 2) & 1;
  }
  else
  {
    dword_62030A20 = 0;
    return 1;
  }
}

/* ===== _GetLcidFromDefault ===== */
/* 62021ACA..62021AE4  26 B */
LCID GetLcidFromDefault()
{
  LCID result; // eax

  LOWORD(dword_62030A20) = dword_62030A20 | 0x104;
  result = GetUserDefaultLCID();
  dword_62030A24 = result;
  Locale = result;
  return result;
}

/* ===== _ProcessCodePage ===== */
/* 62021AE4..62021B4A  102 B */
int __cdecl ProcessCodePage(char *String)
{
  const char *v1; // esi
  int result; // eax
  _BYTE v3[8]; // [esp+4h] [ebp-8h] BYREF

  v1 = String;
  if ( String && *String && strcmp(String, "ACP") )
  {
    if ( strcmp(String, "OCP") )
      return atol(v1);
    result = dword_62030A28(dword_62030A24, 11, v3, 8);
  }
  else
  {
    result = dword_62030A28(dword_62030A24, 4100, v3, 8);
  }
  if ( !result )
    return result;
  v1 = v3;
  return atol(v1);
}

/* ===== _TestDefaultCountry ===== */
/* 62021B4A..62021B69  31 B */
int __cdecl TestDefaultCountry(__int16 a1)
{
  int *v1; // eax

  v1 = dword_6202FE34;
  while ( a1 != *(_WORD *)v1 )
  {
    v1 = (int *)((char *)v1 + 2);
    if ( (int)v1 >= (int)&off_6202FE48 )
      return 1;
  }
  return 0;
}

/* ===== _TestDefaultLanguage ===== */
/* 62021B69..62021BCB  98 B */
BOOL __cdecl TestDefaultLanguage(int a1, int a2)
{
  int v2; // eax
  int PrimaryLen; // esi
  BOOL result; // eax
  _BYTE v5[120]; // [esp+0h] [ebp-78h] BYREF

  v2 = a1 & 0x3FF;
  BYTE1(v2) |= 4u;
  result = 0;
  if ( dword_62030A28(v2, 1, v5, 120) )
  {
    if ( a1 == LcidFromHexString(v5) )
      return 1;
    if ( !a2 )
      return 1;
    PrimaryLen = GetPrimaryLen(dword_62030A18);
    if ( PrimaryLen != strlen(dword_62030A18) )
      return 1;
  }
  return result;
}

/* ===== _IsThisWindowsNT ===== */
/* 62021BCB..62021C01  54 B */
BOOL IsThisWindowsNT()
{
  struct _OSVERSIONINFOA VersionInformation; // [esp+0h] [ebp-94h] BYREF

  VersionInformation.dwOSVersionInfoSize = 148;
  return GetVersionExA(&VersionInformation) && VersionInformation.dwPlatformId == 2;
}

/* ===== _crtGetLocaleInfoA@16 ===== */
/* 62021C01..62021CE7  230 B */
int __stdcall crtGetLocaleInfoA(LCID Locale, LCTYPE LCType, LPSTR lpLCData, int cchData)
{
  int v4; // esi
  int v5; // edi
  int v6; // eax
  unsigned int v7; // ecx
  const char *v9; // eax

  v4 = 0;
  v5 = 26;
  while ( 1 )
  {
    v6 = (v5 + v4) / 2;
    v7 = dword_6202F990[11 * v6];
    if ( Locale == v7 )
      break;
    if ( Locale >= v7 )
      v4 = v6 + 1;
    else
      v5 = v6 - 1;
    if ( v4 > v5 )
      return GetLocaleInfoA(Locale, LCType, lpLCData, cchData);
  }
  switch ( LCType )
  {
    case 1u:
      v9 = &a040a[44 * v6];
      break;
    case 3u:
      v9 = (const char *)&dword_6202F9A0[11 * v6];
      break;
    case 7u:
      v9 = (const char *)&dword_6202F9A8[11 * v6];
      break;
    case 0xBu:
      v9 = (const char *)&dword_6202F9AC[11 * v6];
      break;
    case 0x1001u:
      v9 = (&off_6202F99C)[11 * v6];
      break;
    case 0x1002u:
      v9 = (&off_6202F9A4)[11 * v6];
      break;
    case 0x1004u:
      v9 = &a1252[44 * v6];
      break;
    default:
      return GetLocaleInfoA(Locale, LCType, lpLCData, cchData);
  }
  if ( !v9 || cchData < 1 )
    return GetLocaleInfoA(Locale, LCType, lpLCData, cchData);
  strncpy(lpLCData, v9, cchData - 1);
  lpLCData[cchData - 1] = 0;
  return 1;
}

/* ===== _LcidFromHexString ===== */
/* 62021CE7..62021D20  57 B */
int __cdecl LcidFromHexString(char *a1)
{
  int result; // eax
  char v3; // cl

  for ( result = 0; ; result = v3 + 16 * (result + 268435453) )
  {
    v3 = *a1++;
    if ( !v3 )
      break;
    if ( v3 < 97 || v3 > 102 )
    {
      if ( v3 >= 65 && v3 <= 70 )
        v3 -= 7;
    }
    else
    {
      v3 -= 39;
    }
  }
  return result;
}

/* ===== _GetPrimaryLen ===== */
/* 62021D20..62021D41  33 B */
int __cdecl GetPrimaryLen(char *a1)
{
  int result; // eax
  char v3; // cl

  for ( result = 0; ; ++result )
  {
    v3 = *a1++;
    if ( (v3 < 65 || v3 > 90) && (v3 < 97 || v3 > 122) )
      break;
  }
  return result;
}

/* ===== ___addl ===== */
/* 62021D41..62021D62  33 B */
int __cdecl __addl(unsigned int a1, unsigned int a2, unsigned int *a3)
{
  int result; // eax
  unsigned int v4; // ecx

  result = 0;
  v4 = a1 + a2;
  if ( a1 + a2 < a1 || v4 < a2 )
    result = 1;
  *a3 = v4;
  return result;
}

/* ===== ___add_12 ===== */
/* 62021D62..62021DC0  94 B */
int __cdecl __add_12(unsigned int *a1, unsigned int *a2)
{
  if ( __addl(*a1, *a2, a1) && __addl(a1[1], 1u, a1 + 1) )
    ++a1[2];
  if ( __addl(a1[1], a2[1], a1 + 1) )
    ++a1[2];
  return __addl(a1[2], a2[2], a1 + 2);
}

/* ===== ___shl_12 ===== */
/* 62021DC0..62021DEE  46 B */
_DWORD *__cdecl __shl_12(_DWORD *a1)
{
  _DWORD *result; // eax
  unsigned int v2; // edi
  unsigned int v3; // ecx
  int v4; // esi
  int v5; // ecx

  result = a1;
  v2 = a1[1];
  v3 = *a1;
  *a1 *= 2;
  v4 = (v3 >> 31) | (2 * v2);
  v5 = a1[2];
  a1[1] = v4;
  a1[2] = (v2 >> 31) | (2 * v5);
  return result;
}

/* ===== ___shr_12 ===== */
/* 62021DEE..62021E1B  45 B */
int *__cdecl __shr_12(int *a1)
{
  int *result; // eax
  unsigned int v2; // edx
  int v3; // edi
  int v4; // ecx

  result = a1;
  v2 = a1[2];
  v3 = a1[1];
  a1[1] = *(__int64 *)(a1 + 1) >> 1;
  v4 = (v3 << 31) | ((unsigned int)*a1 >> 1);
  a1[2] = v2 >> 1;
  *a1 = v4;
  return result;
}

/* ===== ___mtold12 ===== */
/* 62021E1B..62021EE2  199 B */
__int16 __cdecl __mtold12(char *a1, int a2, int a3)
{
  unsigned int v4; // ecx
  int v5; // esi
  int v6; // eax
  __int16 result; // ax
  unsigned int v8; // [esp+8h] [ebp-10h] BYREF
  int v9; // [esp+Ch] [ebp-Ch]
  int v10; // [esp+10h] [ebp-8h]
  int v11; // [esp+14h] [ebp-4h]
  int v12; // [esp+28h] [ebp+10h]

  v11 = 16462;
  *(_DWORD *)a3 = 0;
  *(_DWORD *)(a3 + 4) = 0;
  *(_DWORD *)(a3 + 8) = 0;
  if ( a2 )
  {
    v12 = a2;
    do
    {
      v8 = *(_DWORD *)a3;
      v9 = *(_DWORD *)(a3 + 4);
      v10 = *(_DWORD *)(a3 + 8);
      __shl_12((_DWORD *)a3);
      __shl_12((_DWORD *)a3);
      __add_12((unsigned int *)a3, &v8);
      __shl_12((_DWORD *)a3);
      v9 = 0;
      v10 = 0;
      v8 = *a1;
      __add_12((unsigned int *)a3, &v8);
      ++a1;
      --v12;
    }
    while ( v12 );
  }
  while ( !*(_DWORD *)(a3 + 8) )
  {
    v4 = *(_DWORD *)(a3 + 4);
    *(_DWORD *)(a3 + 8) = HIWORD(v4);
    v5 = (v4 << 16) | HIWORD(*(_DWORD *)a3);
    v6 = *(_DWORD *)a3 << 16;
    v11 += 65520;
    *(_DWORD *)(a3 + 4) = v5;
    *(_DWORD *)a3 = v6;
  }
  while ( (*(_DWORD *)(a3 + 8) & 0x8000) == 0 )
  {
    __shl_12((_DWORD *)a3);
    v11 += 0xFFFF;
  }
  result = v11;
  *(_WORD *)(a3 + 10) = v11;
  return result;
}

/* ===== ___strgtold12 ===== */
/* 62021EE2..62022383  1185 B */
int __cdecl __strgtold12(int a1, char **a2, char *a3, int a4, int a5, int a6, int a7)
{
  char *v7; // edi
  int v8; // eax
  char v9; // cl
  char v10; // bl
  char *v12; // eax
  char *v14; // eax
  int v15; // eax
  char *v16; // ecx
  int v17; // esi
  int v18; // eax
  bool v20; // zf
  char *v21; // eax
  int v22; // eax
  int v23; // eax
  char *v24; // ebx
  unsigned int v25; // esi
  __int16 v26; // ax
  __int16 v27; // dx
  __int16 v28; // ax
  int result; // eax
  int v30; // [esp-4h] [ebp-6Ch]
  int v31; // [esp-4h] [ebp-6Ch]
  char v32[23]; // [esp+Ch] [ebp-5Ch] BYREF
  char v33; // [esp+23h] [ebp-45h]
  _WORD v34[3]; // [esp+28h] [ebp-40h] BYREF
  unsigned int v35; // [esp+2Eh] [ebp-3Ah]
  int v36; // [esp+32h] [ebp-36h]
  int v37; // [esp+38h] [ebp-30h]
  int v38; // [esp+3Ch] [ebp-2Ch]
  int v39; // [esp+40h] [ebp-28h]
  int v40; // [esp+44h] [ebp-24h]
  int v41; // [esp+48h] [ebp-20h]
  int v42; // [esp+4Ch] [ebp-1Ch]
  int v43; // [esp+50h] [ebp-18h]
  int v44; // [esp+54h] [ebp-14h]
  int v45; // [esp+58h] [ebp-10h]
  char *v46; // [esp+5Ch] [ebp-Ch]
  int v47; // [esp+60h] [ebp-8h]
  unsigned int v48; // [esp+64h] [ebp-4h]

  v7 = a3;
  v46 = v32;
  v8 = 0;
  v39 = 0;
  v43 = 1;
  v48 = 0;
  v45 = 0;
  v40 = 0;
  v41 = 0;
  v38 = 0;
  v37 = 0;
  v42 = 0;
  v47 = 0;
  v44 = 0;
  while ( 1 )
  {
    v9 = *v7;
    if ( *v7 != 32 && v9 != 9 && v9 != 10 && v9 != 13 )
      break;
    ++v7;
  }
  while ( 2 )
  {
    v10 = *v7++;
    switch ( v8 )
    {
      case 0:
        if ( v10 >= 49 && v10 <= 57 )
          goto LABEL_10;
        if ( v10 == byte_6202D4A4 )
          goto LABEL_12;
        if ( v10 == 43 )
        {
          v39 = 0;
          v8 = 2;
          continue;
        }
        if ( v10 == 45 )
        {
          v39 = 0x8000;
          v8 = 2;
          continue;
        }
        if ( v10 != 48 )
          goto LABEL_108;
        goto LABEL_35;
      case 1:
        v45 = 1;
        if ( v10 >= 49 && v10 <= 57 )
          goto LABEL_10;
        if ( v10 == byte_6202D4A4 )
          goto LABEL_46;
        if ( v10 == 43 || v10 == 45 )
          goto LABEL_30;
        if ( v10 != 48 )
          goto LABEL_25;
        goto LABEL_35;
      case 2:
        if ( v10 >= 49 && v10 <= 57 )
        {
LABEL_10:
          v30 = 3;
LABEL_80:
          v8 = v30;
LABEL_81:
          --v7;
        }
        else
        {
          if ( v10 == byte_6202D4A4 )
          {
LABEL_12:
            v31 = 5;
            goto LABEL_89;
          }
          if ( v10 != 48 )
          {
LABEL_93:
            v7 = a3;
            goto LABEL_110;
          }
LABEL_35:
          v8 = 1;
        }
        continue;
      case 3:
        v45 = 1;
        while ( cbMultiByte <= 1
              ? *((_BYTE *)off_6202D294 + 2 * (unsigned __int8)v10) & 4
              : _isctype((unsigned __int8)v10, 4) )
        {
          if ( v48 >= 0x19 )
          {
            ++v47;
          }
          else
          {
            v12 = v46;
            ++v48;
            ++v46;
            *v12 = v10 - 48;
          }
          v10 = *v7++;
        }
        if ( v10 != byte_6202D4A4 )
          goto LABEL_57;
LABEL_46:
        v8 = 4;
        continue;
      case 4:
        v45 = 1;
        v40 = 1;
        if ( !v48 )
        {
          while ( v10 == 48 )
          {
            --v47;
            v10 = *v7++;
          }
        }
        while ( cbMultiByte <= 1
              ? *((_BYTE *)off_6202D294 + 2 * (unsigned __int8)v10) & 4
              : _isctype((unsigned __int8)v10, 4) )
        {
          if ( v48 < 0x19 )
          {
            v14 = v46;
            ++v48;
            ++v46;
            --v47;
            *v14 = v10 - 48;
          }
          v10 = *v7++;
        }
LABEL_57:
        if ( v10 == 43 || v10 == 45 )
        {
LABEL_30:
          --v7;
          v31 = 11;
        }
        else
        {
LABEL_25:
          if ( v10 <= 67 || v10 > 69 && (v10 <= 99 || v10 > 101) )
          {
LABEL_108:
            --v7;
            goto LABEL_110;
          }
          v31 = 6;
        }
        goto LABEL_89;
      case 5:
        v40 = 1;
        if ( cbMultiByte <= 1 )
          v15 = *((_BYTE *)off_6202D294 + 2 * (unsigned __int8)v10) & 4;
        else
          v15 = _isctype((unsigned __int8)v10, 4);
        if ( !v15 )
          goto LABEL_93;
        v8 = 4;
        goto LABEL_81;
      case 6:
        v16 = v7 - 2;
        a3 = v7 - 2;
        if ( v10 >= 49 && v10 <= 57 )
          goto LABEL_79;
        if ( v10 == 43 )
          goto LABEL_88;
        if ( v10 == 45 )
          goto LABEL_87;
        if ( v10 != 48 )
          goto LABEL_109;
LABEL_70:
        v31 = 8;
        goto LABEL_89;
      case 7:
        if ( v10 >= 49 && v10 <= 57 )
          goto LABEL_79;
        if ( v10 == 48 )
          goto LABEL_70;
        goto LABEL_93;
      case 8:
        v41 = 1;
        while ( v10 == 48 )
          v10 = *v7++;
        if ( v10 < 49 || v10 > 57 )
          goto LABEL_108;
LABEL_79:
        v30 = 9;
        goto LABEL_80;
      case 9:
        v41 = 1;
        v17 = 0;
        while ( 2 )
        {
          if ( cbMultiByte <= 1 )
            v18 = *((_BYTE *)off_6202D294 + 2 * (unsigned __int8)v10) & 4;
          else
            v18 = _isctype((unsigned __int8)v10, 4);
          if ( v18 )
          {
            v17 = v10 + 10 * v17 - 48;
            if ( v17 <= 5200 )
            {
              v10 = *v7++;
              continue;
            }
            v17 = 5201;
          }
          break;
        }
        v42 = v17;
        while ( cbMultiByte <= 1
              ? *((_BYTE *)off_6202D294 + 2 * (unsigned __int8)v10) & 4
              : _isctype((unsigned __int8)v10, 4) )
          v10 = *v7++;
        goto LABEL_108;
      case 11:
        if ( !a7 )
        {
          --v7;
          v8 = 10;
LABEL_91:
          if ( v8 == 10 )
            goto LABEL_110;
          continue;
        }
        v16 = v7 - 1;
        a3 = v7 - 1;
        if ( v10 == 43 )
        {
LABEL_88:
          v31 = 7;
LABEL_89:
          v8 = v31;
          continue;
        }
        if ( v10 == 45 )
        {
LABEL_87:
          v43 = -1;
          v8 = 7;
          continue;
        }
LABEL_109:
        v7 = v16;
LABEL_110:
        v20 = v45 == 0;
        *a2 = v7;
        if ( v20 )
        {
          v27 = 0;
          v26 = 0;
          v25 = 0;
          v24 = 0;
          v44 = 4;
        }
        else
        {
          if ( v48 <= 0x18 )
          {
            v21 = v46;
          }
          else
          {
            if ( v33 >= 5 )
              ++v33;
            v48 = 24;
            v21 = v46 - 1;
            ++v47;
          }
          if ( v48 )
          {
            while ( !*--v21 )
            {
              --v48;
              ++v47;
            }
            __mtold12(v32, v48, (int)v34);
            v22 = v42;
            if ( v43 < 0 )
              v22 = -v42;
            v23 = v47 + v22;
            if ( !v41 )
              v23 += a5;
            if ( !v40 )
              v23 -= a6;
            if ( v23 > 5200 )
            {
              v38 = 1;
              goto LABEL_127;
            }
            if ( v23 >= -5200 )
            {
              __multtenpow12(v34, v23, a4);
              v27 = v34[0];
              v24 = *(char **)&v34[1];
              v25 = v35;
              v26 = v36;
            }
            else
            {
              v37 = 1;
LABEL_127:
              v24 = a3;
              v25 = (unsigned int)a3;
              v26 = (__int16)a3;
              v27 = (__int16)a3;
            }
          }
          else
          {
            v27 = 0;
            v26 = 0;
            v25 = 0;
            v24 = 0;
          }
          if ( v38 )
          {
            v24 = 0;
            v26 = 0x7FFF;
            v25 = 0x80000000;
            v27 = 0;
            v44 = 2;
          }
          else if ( v37 )
          {
            v27 = 0;
            v26 = 0;
            v25 = 0;
            v24 = 0;
            v44 = 1;
          }
        }
        v28 = v39 | v26;
        *(_DWORD *)(a1 + 6) = v25;
        *(_DWORD *)(a1 + 2) = v24;
        *(_WORD *)(a1 + 10) = v28;
        result = v44;
        *(_WORD *)a1 = v27;
        return result;
      default:
        goto LABEL_91;
    }
  }
}

/* ===== ___STRINGTOLD ===== */
/* 620223B3..620223EF  60 B */
int __cdecl __STRINGTOLD(int a1, char **a2, char *a3, int a4)
{
  int v4; // esi
  unsigned __int16 v6[6]; // [esp+4h] [ebp-Ch] BYREF

  v4 = __strgtold12((int)v6, a2, a3, a4, 0, 0, 0);
  if ( _ld12told(v6, a1) == 1 )
    return v4 | 2;
  return v4;
}

/* ===== _$I10_OUTPUT ===== */
/* 620223EF..62022682  659 B */
int __cdecl _I10_OUTPUT(__int64 a1, int a2, int a3, char a4, int a5)
{
  int v5; // ebx
  __int16 v6; // cx
  unsigned __int16 v7; // dx
  int v8; // edi
  int v9; // esi
  bool v10; // zf
  int v11; // edi
  int v12; // esi
  int i; // esi
  int v14; // eax
  char v15; // al
  _BYTE *v16; // ecx
  char v17; // cl
  _BYTE *v18; // eax
  bool v19; // cc
  _BYTE *v20; // ecx
  char v21; // al
  _BYTE v23[12]; // [esp+Ch] [ebp-1Ch] BYREF
  _BYTE v24[12]; // [esp+18h] [ebp-10h] BYREF
  int v25; // [esp+24h] [ebp-4h]

  v5 = a5;
  v6 = a2 & 0x8000;
  memset(v23, 204, 10);
  v23[10] = -5;
  v23[11] = 63;
  v25 = 1;
  v7 = a2 & 0x7FFF;
  if ( (a2 & 0x8000u) == 0 )
    *(_BYTE *)(a5 + 2) = 32;
  else
    *(_BYTE *)(a5 + 2) = 45;
  v8 = HIDWORD(a1);
  if ( !v7 && !a1 )
    goto LABEL_6;
  if ( v7 == 0x7FFF )
  {
    *(_WORD *)v5 = 1;
    if ( (v8 != 0x80000000 || (_DWORD)a1) && (v8 & 0x40000000) == 0 )
    {
      strcpy((char *)(v5 + 4), "1#SNAN");
LABEL_22:
      *(_BYTE *)(v5 + 3) = 6;
      return 0;
    }
    if ( v6 && v8 == -1073741824 )
    {
      if ( !(_DWORD)a1 )
      {
        strcpy((char *)(v5 + 4), "1#IND");
LABEL_19:
        *(_BYTE *)(v5 + 3) = 5;
        return 0;
      }
    }
    else if ( v8 == 0x80000000 && !(_DWORD)a1 )
    {
      strcpy((char *)(v5 + 4), "1#INF");
      goto LABEL_19;
    }
    strcpy((char *)(v5 + 4), "1#QNAN");
    goto LABEL_22;
  }
  *(_WORD *)v24 = 0;
  *(_WORD *)&v24[10] = v7;
  v9 = (77 * (HIBYTE(v7) + 2 * HIBYTE(HIDWORD(a1))) + 19728 * v7 - 323162868) >> 16;
  *(_QWORD *)&v24[2] = a1;
  __multtenpow12(v24, -(__int16)v9, 1);
  if ( *(_WORD *)&v24[10] >= 0x3FFFu )
  {
    LOWORD(v9) = v9 + 1;
    __ld12mul(v24, v23);
  }
  v10 = (a4 & 1) == 0;
  *(_WORD *)v5 = v9;
  if ( v10 )
  {
    v11 = a3;
    goto LABEL_29;
  }
  v11 = (__int16)v9 + a3;
  if ( v11 > 0 )
  {
LABEL_29:
    if ( v11 > 21 )
      v11 = 21;
    v12 = *(unsigned __int16 *)&v24[10] - 16382;
    *(_WORD *)&v24[10] = 0;
    a5 = 8;
    do
    {
      __shl_12(v24);
      --a5;
    }
    while ( a5 );
    if ( v12 < 0 )
    {
      for ( i = (unsigned __int8)-(char)v12; i; --i )
        __shr_12((int *)v24);
    }
    v14 = v5 + 4;
    a5 = v5 + 4;
    if ( v11 + 1 > 0 )
    {
      a3 = v11 + 1;
      do
      {
        a1 = *(_QWORD *)v24;
        a2 = *(_DWORD *)&v24[8];
        __shl_12(v24);
        __shl_12(v24);
        __add_12((unsigned int *)v24, (unsigned int *)&a1);
        __shl_12(v24);
        v15 = v24[11];
        v16 = (_BYTE *)a5;
        v24[11] = 0;
        ++a5;
        v10 = a3-- == 1;
        *v16 = v15 + 48;
      }
      while ( !v10 );
      v14 = a5;
    }
    v17 = *(_BYTE *)(v14 - 1);
    v18 = (_BYTE *)(v14 - 2);
    v19 = v17 < 53;
    v20 = (_BYTE *)(v5 + 4);
    if ( v19 )
    {
      while ( v18 >= v20 )
      {
        if ( *v18 != 48 )
        {
          if ( v18 >= v20 )
            goto LABEL_47;
          break;
        }
        --v18;
      }
      *(_WORD *)v5 = 0;
      *(_BYTE *)(v5 + 2) = 32;
      *(_BYTE *)(v5 + 3) = 1;
      *v20 = 48;
      goto LABEL_54;
    }
    while ( v18 >= v20 )
    {
      if ( *v18 != 57 )
      {
        if ( v18 >= v20 )
          goto LABEL_46;
        break;
      }
      *v18-- = 48;
    }
    ++v18;
    ++*(_WORD *)v5;
LABEL_46:
    ++*v18;
LABEL_47:
    v21 = (_BYTE)v18 - v5 - 3;
    *(_BYTE *)(v5 + 3) = v21;
    *(_BYTE *)(v21 + v5 + 4) = 0;
    return v25;
  }
LABEL_6:
  *(_WORD *)v5 = 0;
  *(_BYTE *)(v5 + 2) = 32;
  *(_BYTE *)(v5 + 3) = 1;
  *(_BYTE *)(v5 + 4) = 48;
LABEL_54:
  *(_BYTE *)(v5 + 5) = 0;
  return 1;
}

/* ===== __chsize_lk ===== */
/* 620226DB..62022800  293 B */
int __cdecl _chsize_lk(int FileHandle, LONG lDistanceToMove)
{
  int v2; // esi
  DWORD v3; // eax
  int v4; // edi
  DWORD v5; // eax
  int v6; // eax
  void *osfhandle; // eax
  BOOL v8; // eax
  DWORD LastError; // edi
  _BYTE Buffer[4096]; // [esp+8h] [ebp-1004h] BYREF
  LONG v12; // [esp+1008h] [ebp-4h]
  LONG lDistanceToMovea; // [esp+1018h] [ebp+Ch]

  v2 = 0;
  v12 = _lseek_lk(FileHandle, 0, 1u);
  if ( v12 == -1 )
    return -1;
  v3 = _lseek_lk(FileHandle, 0, 2u);
  if ( v3 == -1 )
    return -1;
  v4 = lDistanceToMove - v3;
  if ( (int)(lDistanceToMove - v3) <= 0 )
  {
    if ( (int)(lDistanceToMove - v3) < 0 )
    {
      _lseek_lk(FileHandle, lDistanceToMove, 0);
      osfhandle = (void *)_get_osfhandle(FileHandle);
      v8 = SetEndOfFile(osfhandle);
      v2 = v8 - 1;
      if ( !v8 )
      {
        *_errno() = 13;
        LastError = GetLastError();
        *__doserrno() = LastError;
      }
    }
  }
  else
  {
    memset(Buffer, 0, sizeof(Buffer));
    lDistanceToMovea = _setmode_lk(FileHandle, 0x8000);
    while ( 1 )
    {
      v5 = 4096;
      if ( v4 < 4096 )
        v5 = v4;
      v6 = _write_lk(FileHandle, Buffer, v5);
      if ( v6 == -1 )
        break;
      v4 -= v6;
      if ( v4 <= 0 )
        goto LABEL_13;
    }
    if ( *__doserrno() == 5 )
      *_errno() = 13;
    v2 = -1;
LABEL_13:
    _setmode_lk(FileHandle, lDistanceToMovea);
  }
  _lseek_lk(FileHandle, v12, 0);
  return v2;
}

/* ===== __Getdays ===== */
/* 62022800..6202288F  143 B */
char *__cdecl _Getdays()
{
  const char **v0; // esi
  int v1; // ebx
  size_t v2; // edi
  size_t v3; // eax
  bool v4; // zf
  char *v5; // esi
  const char **v6; // edi
  int v7; // ebx
  char *v8; // esi
  char *v9; // eax
  char *v10; // esi
  char *v11; // eax
  const char **v13; // [esp+Ch] [ebp-8h]
  int v14; // [esp+10h] [ebp-4h]
  char *v15; // [esp+10h] [ebp-4h]

  v0 = (const char **)Src;
  v13 = (const char **)Src;
  v1 = 0;
  v14 = 7;
  do
  {
    v2 = strlen(v0[7]);
    v3 = v1 + strlen(*v0++);
    v4 = v14-- == 1;
    v1 = v3 + v2 + 2;
  }
  while ( !v4 );
  v5 = (char *)malloc(v3 + v2 + 3);
  v15 = v5;
  if ( v5 )
  {
    v6 = v13;
    v7 = 7;
    do
    {
      *v5 = 58;
      v8 = v5 + 1;
      v9 = strcpy(v8, *v6);
      v10 = &v8[strlen(v9)];
      *v10++ = 58;
      v11 = strcpy(v10, v6[7]);
      v5 = &v10[strlen(v11)];
      ++v6;
      --v7;
    }
    while ( v7 );
    *v5 = 0;
  }
  return v15;
}

/* ===== __Getmonths ===== */
/* 6202288F..62022924  149 B */
char *__cdecl _Getmonths()
{
  char *v0; // edi
  const char **v1; // esi
  size_t v2; // ebx
  size_t v3; // eax
  bool v4; // zf
  int v5; // eax
  char *v6; // esi
  const char **v7; // edi
  int v8; // ebx
  char *v9; // esi
  char *v10; // eax
  char *v11; // esi
  char *v12; // eax
  int v14; // [esp+Ch] [ebp-8h]
  char *v15; // [esp+Ch] [ebp-8h]
  int v16; // [esp+10h] [ebp-4h]

  v16 = 0;
  v0 = (char *)Src;
  v14 = 12;
  v1 = (const char **)((char *)Src + 56);
  do
  {
    v2 = strlen(v1[12]);
    v3 = strlen(*v1++);
    v4 = v14-- == 1;
    v5 = v16 + v3 + v2 + 2;
    v16 = v5;
  }
  while ( !v4 );
  v6 = (char *)malloc(v5 + 1);
  v15 = v6;
  if ( v6 )
  {
    v7 = (const char **)(v0 + 104);
    v8 = 12;
    do
    {
      *v6 = 58;
      v9 = v6 + 1;
      v10 = strcpy(v9, *(v7 - 12));
      v11 = &v9[strlen(v10)];
      *v11++ = 58;
      v12 = strcpy(v11, *v7);
      v6 = &v11[strlen(v12)];
      ++v7;
      --v8;
    }
    while ( v8 );
    *v6 = 0;
  }
  return v15;
}

/* ===== __Gettnames ===== */
/* 62022924..62022B56  562 B */
void *__cdecl _Gettnames()
{
  const char **v0; // esi
  int v1; // edi
  size_t v2; // eax
  bool v3; // zf
  size_t v4; // eax
  size_t v5; // ebx
  size_t v6; // edi
  size_t v7; // edi
  size_t v8; // edi
  size_t v9; // eax
  char *v10; // eax
  _DWORD *v11; // ebx
  char *v12; // edi
  char *v13; // eax
  char *v14; // edi
  char *v15; // eax
  size_t v16; // eax
  const char **v17; // eax
  char *v18; // eax
  char *v19; // edi
  char *v20; // eax
  size_t v21; // eax
  char *v22; // eax
  char *v23; // edi
  char *v24; // eax
  char *v25; // edi
  char *v26; // eax
  char *v27; // edi
  char *v28; // eax
  size_t v30; // [esp+Ch] [ebp-10h]
  size_t v31; // [esp+Ch] [ebp-10h]
  int v32; // [esp+Ch] [ebp-10h]
  int v33; // [esp+Ch] [ebp-10h]
  int v34; // [esp+10h] [ebp-Ch]
  int v35; // [esp+10h] [ebp-Ch]
  char **v36; // [esp+10h] [ebp-Ch]
  char **v37; // [esp+10h] [ebp-Ch]
  const char **v38; // [esp+14h] [ebp-8h]
  const char **v39; // [esp+14h] [ebp-8h]
  int v40; // [esp+14h] [ebp-8h]
  const char **v41; // [esp+18h] [ebp-4h]
  const char **i; // [esp+18h] [ebp-4h]

  v0 = (const char **)Src;
  v1 = 0;
  v38 = (const char **)Src;
  v34 = 7;
  do
  {
    v30 = strlen(v38[7]);
    v2 = strlen(*v38++);
    v3 = v34-- == 1;
    v1 += v2 + v30 + 2;
  }
  while ( !v3 );
  v35 = 12;
  v39 = (const char **)((char *)Src + 56);
  do
  {
    v31 = strlen(v39[12]);
    v4 = strlen(*v39++);
    v3 = v35-- == 1;
    v1 += v4 + v31 + 2;
  }
  while ( !v3 );
  v5 = strlen(*((const char **)Src + 38));
  v6 = v1 + strlen(*((const char **)Src + 39)) + v5 + 2;
  v7 = v6 + strlen(*((const char **)Src + 40)) + 1;
  v8 = v7 + strlen(*((const char **)Src + 41)) + 1;
  v9 = strlen(*((const char **)Src + 42));
  v10 = (char *)malloc(v8 + v9 + 173);
  v11 = v10;
  if ( v10 )
  {
    v12 = v10 + 172;
    memcpy_0(v10, Src, 0xACu);
    v40 = (char *)v11 - (char *)v0;
    v36 = (char **)v11;
    v41 = v0 + 7;
    v32 = 7;
    do
    {
      *v36 = v12;
      v13 = strcpy(v12, *(v41 - 7));
      v14 = &v12[strlen(v13) + 1];
      *(const char **)((char *)v41 + v40) = v14;
      v15 = strcpy(v14, *v41);
      v16 = strlen(v15);
      ++v36;
      ++v41;
      v3 = v32-- == 1;
      v12 = &v14[v16 + 1];
    }
    while ( !v3 );
    v33 = 12;
    v37 = (char **)(v11 + 26);
    v17 = v0 + 14;
    for ( i = v0 + 14; ; v17 = i )
    {
      *(const char **)((char *)v17 + v40) = v12;
      v18 = strcpy(v12, *v17);
      v19 = &v12[strlen(v18) + 1];
      *v37 = v19;
      v20 = strcpy(v19, i[12]);
      v21 = strlen(v20);
      ++i;
      ++v37;
      v3 = v33-- == 1;
      v12 = &v19[v21 + 1];
      if ( v3 )
        break;
    }
    v11[38] = v12;
    v22 = strcpy(v12, v0[38]);
    v23 = &v12[strlen(v22) + 1];
    v11[39] = v23;
    v24 = strcpy(v23, v0[39]);
    v25 = &v23[strlen(v24) + 1];
    v11[40] = v25;
    v26 = strcpy(v25, v0[40]);
    v27 = &v25[strlen(v26) + 1];
    v11[41] = v27;
    v28 = strcpy(v27, v0[41]);
    v11[42] = &v27[strlen(v28) + 1];
  }
  return v11;
}

/* ===== sub_62022B71 ===== */
/* 62022B71..62022C6B  250 B */
unsigned int __cdecl sub_62022B71(unsigned __int8 *a1, unsigned int a2, unsigned __int8 *a3, int a4, void *a5)
{
  void *v5; // eax
  unsigned __int8 *v6; // esi
  unsigned __int8 v7; // al
  char *v8; // esi
  int v10; // [esp+Ch] [ebp-8h]
  unsigned int v11; // [esp+10h] [ebp-4h] BYREF

  v11 = a2;
  InterlockedIncrement(&dword_62030B18);
  if ( dword_62030B14 )
  {
    InterlockedDecrement(&dword_62030B18);
    _lock(19);
    v10 = 1;
  }
  else
  {
    v10 = 0;
  }
  v5 = a5;
  if ( !a5 )
    v5 = Src;
  a5 = v5;
  if ( v11 )
  {
    v6 = a3;
    do
    {
      v7 = *v6;
      if ( !*v6 )
        break;
      if ( v7 == 37 )
      {
        dword_62030B0C = 0;
        v8 = (char *)(v6 + 1);
        if ( *v8 == 35 )
        {
          dword_62030B0C = 1;
          ++v8;
        }
        _expandtime(*v8, a4, &a1, &v11, a5);
        v6 = (unsigned __int8 *)(v8 + 1);
      }
      else
      {
        if ( *((char *)off_6202D294 + 2 * v7 + 1) < 0 && v11 > 1 )
        {
          *a1++ = v7;
          ++v6;
          --v11;
        }
        *a1++ = *v6++;
        --v11;
      }
    }
    while ( v11 );
  }
  if ( v10 )
    _unlock(19);
  else
    InterlockedDecrement(&dword_62030B18);
  if ( !v11 )
    return 0;
  *a1 = 0;
  return a2 - v11;
}

/* ===== __expandtime ===== */
/* 62022C6B..6202305A  1007 B */
int __cdecl _expandtime(char a1, _DWORD *a2, _DWORD *a3, _DWORD *a4, int a5)
{
  int result; // eax
  int v6; // edx
  _DWORD *v7; // eax
  int v8; // ecx
  int v9; // esi
  int v10; // ecx
  int v11; // edi
  int v12; // eax
  int v13; // [esp-Ch] [ebp-18h]
  _DWORD *v14; // [esp-8h] [ebp-14h]
  _DWORD *v15; // [esp-8h] [ebp-14h]
  _DWORD *v16; // [esp-4h] [ebp-10h]
  _DWORD *v17; // [esp-4h] [ebp-10h]

  if ( a1 <= 90 )
  {
    if ( a1 != 90 )
    {
      if ( a1 > 77 )
      {
        if ( a1 == 83 )
        {
          dword_62030B10 = dword_62030B0C;
          return _store_num(*a2, 2, a3, a4);
        }
        if ( a1 == 85 )
        {
          dword_62030B10 = dword_62030B0C;
          v7 = a2;
          v9 = a2[6];
        }
        else
        {
          if ( a1 != 87 )
          {
            if ( a1 == 88 )
            {
              dword_62030B0C = 0;
              return _store_winword(*(char **)(a5 + 168), (int)a2, (int)a3, (int)a4, a5);
            }
            else
            {
              result = a1 - 89;
              if ( a1 == 89 )
              {
                dword_62030B10 = dword_62030B0C;
                return _store_num(a2[5] % 100 + 100 * (a2[5] / 100 + 19), 4, a3, a4);
              }
            }
            return result;
          }
          dword_62030B10 = dword_62030B0C;
          v7 = a2;
          v8 = a2[6];
          if ( v8 )
            v9 = v8 - 1;
          else
            v9 = 6;
        }
        v10 = v7[7];
        if ( v10 >= v9 )
        {
          v11 = v10 / 7;
          if ( v10 % 7 >= v9 )
            ++v11;
        }
        else
        {
          v11 = 0;
        }
        return _store_num(v11, 2, a3, a4);
      }
      else
      {
        switch ( a1 )
        {
          case 'M':
            dword_62030B10 = dword_62030B0C;
            return _store_num(a2[1], 2, a3, a4);
          case '%':
            *(_BYTE *)(*a3)++ = 37;
            result = (int)a4;
            --*a4;
            break;
          case 'A':
            return _store_str(*(_DWORD *)(a5 + 4 * a2[6] + 28), a3, a4);
          case 'B':
            return _store_str(*(_DWORD *)(a5 + 4 * a2[4] + 104), a3, a4);
          case 'H':
            dword_62030B10 = dword_62030B0C;
            return _store_num(a2[2], 2, a3, a4);
          default:
            result = a1 - 73;
            if ( a1 != 73 )
              return result;
            dword_62030B10 = dword_62030B0C;
            v6 = a2[2] % 12;
            if ( !v6 )
              v6 = 12;
            v16 = a4;
            v14 = a3;
            return _store_num(v6, 2, v14, v16);
        }
      }
      return result;
    }
LABEL_59:
    __tzset();
    return _store_str((&lpMultiByteStr)[a2[8] != 0], a3, a4);
  }
  if ( a1 <= 109 )
  {
    switch ( a1 )
    {
      case 'm':
        v17 = a4;
        dword_62030B10 = dword_62030B0C;
        v15 = a3;
        v12 = a2[4];
        v13 = 2;
        break;
      case 'a':
        return _store_str(*(_DWORD *)(a5 + 4 * a2[6]), a3, a4);
      case 'b':
        return _store_str(*(_DWORD *)(a5 + 4 * a2[4] + 56), a3, a4);
      case 'c':
        if ( dword_62030B0C )
        {
          dword_62030B0C = 0;
          result = _store_winword(*(char **)(a5 + 164), (int)a2, (int)a3, (int)a4, a5);
        }
        else
        {
          result = _store_winword(*(char **)(a5 + 160), (int)a2, (int)a3, (int)a4, a5);
        }
        if ( *a4 )
        {
          *(_BYTE *)(*a3)++ = 32;
          --*a4;
          return _store_winword(*(char **)(a5 + 168), (int)a2, (int)a3, (int)a4, a5);
        }
        return result;
      case 'd':
        dword_62030B10 = dword_62030B0C;
        return _store_num(a2[3], 2, a3, a4);
      default:
        result = a1 - 106;
        if ( a1 != 106 )
          return result;
        v17 = a4;
        dword_62030B10 = dword_62030B0C;
        v15 = a3;
        v12 = a2[7];
        v13 = 3;
        break;
    }
    return _store_num(v12 + 1, v13, v15, v17);
  }
  switch ( a1 )
  {
    case 'p':
      if ( (int)a2[2] > 11 )
        return _store_str(*(_DWORD *)(a5 + 156), a3, a4);
      else
        return _store_str(*(_DWORD *)(a5 + 152), a3, a4);
    case 'w':
      dword_62030B10 = dword_62030B0C;
      return _store_num(a2[6], 1, a3, a4);
    case 'x':
      if ( !dword_62030B0C )
        return _store_winword(*(char **)(a5 + 160), (int)a2, (int)a3, (int)a4, a5);
      dword_62030B0C = 0;
      return _store_winword(*(char **)(a5 + 164), (int)a2, (int)a3, (int)a4, a5);
    case 'y':
      v16 = a4;
      dword_62030B10 = dword_62030B0C;
      v14 = a3;
      v6 = a2[5] % 100;
      return _store_num(v6, 2, v14, v16);
  }
  result = a1 - 122;
  if ( a1 == 122 )
    goto LABEL_59;
  return result;
}

/* ===== __store_str ===== */
/* 6202305A..62023081  39 B */
void __cdecl _store_str(_BYTE *a1, _DWORD *a2, _DWORD *a3)
{
  if ( *a3 )
  {
    do
    {
      if ( !*a1 )
        break;
      *(_BYTE *)(*a2)++ = *a1++;
    }
    while ( (*a3)-- != 1 );
  }
}

/* ===== __store_num ===== */
/* 62023081..620230F0  111 B */
int __cdecl _store_num(int a1, unsigned int a2, _DWORD *a3, unsigned int *a4)
{
  int result; // eax
  unsigned int v5; // ecx
  int v6; // [esp+4h] [ebp-4h]

  result = 0;
  v6 = 0;
  if ( dword_62030B10 )
    return _store_number(a1, a3, a4);
  if ( a2 >= *a4 )
  {
    *a4 = 0;
  }
  else
  {
    v5 = a2 - 1;
    if ( a2 )
    {
      do
      {
        *(_BYTE *)(*a3 + v5) = a1 % 10 + 48;
        ++v6;
        --v5;
        a1 /= 10;
      }
      while ( v5 != -1 );
    }
    result = v6;
    *a3 += v6;
    *a4 -= v6;
  }
  return result;
}

/* ===== __store_number ===== */
/* 620230F0..62023139  73 B */
char *__cdecl _store_number(int a1, char **a2, _DWORD *a3)
{
  char *v3; // ecx
  char *result; // eax
  char *v5; // ecx
  char v6; // dl

  v3 = *a2;
  do
  {
    if ( *a3 <= 1u )
      break;
    *v3++ = a1 % 10 + 48;
    --*a3;
    a1 /= 10;
  }
  while ( a1 > 0 );
  result = *a2;
  *a2 = v3;
  v5 = v3 - 1;
  do
  {
    v6 = *v5;
    *v5-- = *result;
    *result++ = v6;
  }
  while ( result < v5 );
  return result;
}

/* ===== __store_winword ===== */
/* 62023139..62023408  719 B */
void __cdecl _store_winword(char *String1, _DWORD *a2, _DWORD *a3, _DWORD *a4, int a5)
{
  char *v5; // ebx
  int v8; // ecx
  _BYTE *v9; // eax
  char v10; // dl
  int v11; // ecx
  int v12; // ecx
  int v13; // ecx
  int v14; // ecx
  char *v15; // ebx
  unsigned __int8 v16; // al
  int v17; // ecx
  int v18; // ecx
  int v19; // ecx
  unsigned __int8 *v20; // eax
  int v21; // ecx
  int v22; // ecx
  int v23; // ecx
  char *String1a; // [esp+18h] [ebp+8h]
  int v25; // [esp+20h] [ebp+10h]
  int v26; // [esp+20h] [ebp+10h]
  char v27; // [esp+24h] [ebp+14h]

  v5 = String1;
  while ( *v5 )
  {
    v8 = 0;
    if ( !*a4 )
      return;
    dword_62030B10 = 0;
    v25 = (int)(v5 + 1);
    do
    {
      v9 = (_BYTE *)v25;
      v10 = *v5;
      ++v8;
      ++v25;
    }
    while ( *v9 == *v5 );
    v26 = v25 - 1;
    String1a = (char *)v8;
    if ( v10 > 100 )
    {
      switch ( v10 )
      {
        case 'h':
          v23 = v8 - 1;
          if ( v23 )
          {
            if ( v23 != 1 )
            {
LABEL_12:
              if ( *((char *)off_6202D294 + 2 * (unsigned __int8)v10 + 1) < 0 )
              {
                ++v5;
                *(_BYTE *)(*a3)++ = v10;
                --*a4;
              }
              *(_BYTE *)(*a3)++ = *v5++;
              --*a4;
              continue;
            }
          }
          else
          {
            dword_62030B10 = 1;
          }
          v27 = 73;
          break;
        case 'm':
          v22 = v8 - 1;
          if ( v22 )
          {
            if ( v22 != 1 )
              goto LABEL_12;
          }
          else
          {
            dword_62030B10 = 1;
          }
          v27 = 77;
          break;
        case 's':
          v21 = v8 - 1;
          if ( v21 )
          {
            if ( v21 != 1 )
              goto LABEL_12;
          }
          else
          {
            dword_62030B10 = 1;
          }
          v27 = 83;
          break;
        case 't':
          if ( (int)a2[2] > 11 )
            v20 = *(unsigned __int8 **)(a5 + 156);
          else
            v20 = *(unsigned __int8 **)(a5 + 152);
          if ( v8 > 0 )
          {
            do
            {
              if ( !*a4 )
                break;
              if ( *((char *)off_6202D294 + 2 * *v20 + 1) < 0 && *a4 > 1u )
              {
                *(_BYTE *)(*a3)++ = *v20++;
                --*a4;
              }
              *(_BYTE *)(*a3)++ = *v20++;
              --*a4;
              --String1a;
            }
            while ( (int)String1a > 0 );
          }
          goto LABEL_73;
        case 'y':
          if ( v8 == 2 )
          {
            v27 = 121;
          }
          else
          {
            if ( v8 != 4 )
              goto LABEL_12;
            v27 = 89;
          }
          break;
        default:
          goto LABEL_12;
      }
    }
    else
    {
      switch ( v10 )
      {
        case 'd':
          v17 = v8 - 1;
          if ( v17 )
          {
            v18 = v17 - 1;
            if ( v18 )
            {
              v19 = v18 - 1;
              if ( v19 )
              {
                if ( v19 != 1 )
                  goto LABEL_12;
                v27 = 65;
              }
              else
              {
                v27 = 97;
              }
              break;
            }
          }
          else
          {
            dword_62030B10 = 1;
          }
          v27 = 100;
          break;
        case '\'':
          if ( (v8 & 1) != 0 )
          {
            for ( v5 += v8; ; ++v5 )
            {
              v16 = *v5;
              if ( !*v5 || !*a4 )
                break;
              if ( v16 == 39 )
              {
                ++v5;
                goto LABEL_15;
              }
              if ( *((char *)off_6202D294 + 2 * v16 + 1) < 0 && *a4 > 1u )
              {
                *(_BYTE *)(*a3)++ = v16;
                ++v5;
                --*a4;
              }
              *(_BYTE *)(*a3)++ = *v5;
              --*a4;
            }
          }
          else
          {
            v5 += v8;
          }
          continue;
        case 'A':
          goto LABEL_30;
        case 'H':
          v14 = v8 - 1;
          if ( v14 )
          {
            if ( v14 != 1 )
              goto LABEL_12;
          }
          else
          {
            dword_62030B10 = 1;
          }
          v27 = 72;
          break;
        case 'M':
          v11 = v8 - 1;
          if ( v11 )
          {
            v12 = v11 - 1;
            if ( v12 )
            {
              v13 = v12 - 1;
              if ( v13 )
              {
                if ( v13 != 1 )
                  goto LABEL_12;
                v27 = 66;
              }
              else
              {
                v27 = 98;
              }
              break;
            }
          }
          else
          {
            dword_62030B10 = 1;
          }
          v27 = 109;
          break;
        case 'a':
LABEL_30:
          if ( !_strcmpi(v5, "am/pm") )
          {
            v15 = v5 + 5;
            goto LABEL_34;
          }
          if ( !_strcmpi(v5, "a/p") )
          {
            v15 = v5 + 3;
LABEL_34:
            v26 = (int)v15;
          }
          v27 = 112;
          break;
        default:
          goto LABEL_12;
      }
    }
    _expandtime(v27, a2, a3, a4, a5);
LABEL_73:
    v5 = (char *)v26;
LABEL_15:
    ;
  }
}

/* ===== ___getlocaleinfo ===== */
/* 62023408..62023540  312 B */
int __cdecl __getlocaleinfo(int a1, LCID Locale, LCTYPE LCType, char **a4)
{
  char *v4; // edi
  size_t LocaleInfoA; // esi
  size_t v6; // eax
  int v7; // esi
  CHAR *v8; // eax
  char *v9; // eax
  WCHAR *v11; // esi
  unsigned __int8 v12; // bl
  int v13; // eax
  char Source[128]; // [esp+Ch] [ebp-80h] BYREF
  int v15; // [esp+94h] [ebp+8h]

  if ( a1 == 1 )
  {
    v4 = Source;
    v15 = 0;
    LocaleInfoA = __crtGetLocaleInfoA(Locale, LCType, Source, 128, 0);
    if ( !LocaleInfoA )
    {
      if ( GetLastError() != 122 )
        return -1;
      v6 = __crtGetLocaleInfoA(Locale, LCType, 0, 0, 0);
      v7 = v6;
      if ( !v6 )
        return -1;
      v8 = (CHAR *)malloc(v6);
      v4 = v8;
      if ( !v8 )
        return -1;
      v15 = 1;
      LocaleInfoA = __crtGetLocaleInfoA(Locale, LCType, v8, v7, 0);
      if ( !LocaleInfoA )
        goto LABEL_9;
    }
    v9 = (char *)malloc(LocaleInfoA);
    *a4 = v9;
    if ( !v9 )
    {
      if ( !v15 )
        return -1;
LABEL_9:
      sub_62017455(v4);
      return -1;
    }
    strncpy(v9, v4, LocaleInfoA);
    if ( v15 )
      sub_62017455(v4);
  }
  else
  {
    if ( a1 )
      return -1;
    v11 = &LCData;
    if ( !__crtGetLocaleInfoW(Locale, LCType, &LCData, 4, 0) )
      return -1;
    *(_BYTE *)a4 = 0;
    do
    {
      v12 = *(_BYTE *)v11;
      if ( cbMultiByte <= 1 )
        v13 = *((_BYTE *)off_6202D294 + 2 * v12) & 4;
      else
        v13 = _isctype(v12, 4);
      if ( !v13 )
        break;
      ++v11;
      *(_BYTE *)a4 = v12 + 10 * *(_BYTE *)a4 - 48;
    }
    while ( (int)v11 < (int)&dword_62030A38 );
  }
  return 0;
}

/* ===== sub_62023540 ===== */
/* 62023540..62023546  6 B */
int (**sub_62023540())[2]
{
  return off_620301F8;
}

/* ===== ___crtGetStringTypeW ===== */
/* 62023546..6202370B  453 B */
BOOL __cdecl __crtGetStringTypeW(
        DWORD dwInfoType,
        LPCWCH lpSrcStr,
        int cchSrc,
        LPWORD lpCharType,
        UINT CodePage,
        LCID Locale)
{
  int v6; // eax
  int v8; // eax
  size_t v9; // esi
  int v10; // eax
  void *v11; // esp
  int v12; // eax
  void *v13; // esp
  LCID v14; // eax
  WORD *v15; // esi
  WORD v16[6]; // [esp+0h] [ebp-38h] BYREF
  LPSTR lpMultiByteStr; // [esp+Ch] [ebp-2Ch]
  int v18; // [esp+10h] [ebp-28h]
  WORD *v19; // [esp+14h] [ebp-24h]
  BOOL StringTypeA; // [esp+18h] [ebp-20h]
  WORD CharType; // [esp+1Ch] [ebp-1Ch] BYREF
  CPPEH_RECORD ms_exc; // [esp+20h] [ebp-18h]

  v6 = dword_62030A3C;
  if ( !dword_62030A3C )
  {
    if ( GetStringTypeW(1u, &String2, 1, &CharType) )
    {
      v6 = 1;
    }
    else
    {
      if ( !GetStringTypeA(0, 1u, String1, 1, &CharType) )
        return 0;
      v6 = 2;
    }
    dword_62030A3C = v6;
  }
  if ( v6 == 1 )
    return GetStringTypeW(dwInfoType, lpSrcStr, cchSrc, lpCharType);
  if ( v6 == 2 )
  {
    if ( !CodePage )
      CodePage = dword_6203099C;
    v8 = WideCharToMultiByte(CodePage, 0x220u, lpSrcStr, cchSrc, 0, 0, 0, 0);
    v9 = v8;
    v18 = v8;
    if ( v8 )
    {
      v10 = v8 + 3;
      LOBYTE(v10) = v10 & 0xFC;
      v11 = alloca(v10);
      ms_exc.old_esp = (DWORD)v16;
      lpMultiByteStr = (LPSTR)v16;
      memset(v16, 0, v9);
      ms_exc.registration.TryLevel = -1;
      if ( lpMultiByteStr )
      {
        if ( WideCharToMultiByte(CodePage, 0x220u, lpSrcStr, cchSrc, lpMultiByteStr, v9, 0, 0) )
        {
          v12 = 2 * v9 + 5;
          LOBYTE(v12) = v12 & 0xFC;
          v13 = alloca(v12);
          ms_exc.old_esp = (DWORD)v16;
          v19 = v16;
          ms_exc.registration.TryLevel = -1;
          if ( v16 )
          {
            v14 = Locale;
            if ( !Locale )
              v14 = dword_6203098C;
            v15 = &v16[cchSrc];
            *v15 = -1;
            *(v15 - 1) = -1;
            StringTypeA = GetStringTypeA(v14, dwInfoType, lpMultiByteStr, v18, v16);
            if ( *(v15 - 1) != 0xFFFF && *v15 == 0xFFFF )
            {
              memcpy(lpCharType, v16, 2 * cchSrc);
              return StringTypeA;
            }
          }
        }
      }
    }
  }
  return 0;
}

/* ===== __itoa ===== */
/* 6202370B..62023738  45 B */
char *__cdecl _itoa(int Value, char *Buffer, int Radix)
{
  if ( Radix == 10 && Value < 0 )
    xtoa(Value, Buffer, 10, 1);
  else
    xtoa(Value, Buffer, Radix, 0);
  return Buffer;
}

/* ===== _xtoa ===== */
/* 62023738..62023794  92 B */
char __cdecl xtoa(unsigned int a1, char *a2, unsigned int a3, int a4)
{
  char *v4; // ecx
  unsigned int v5; // esi
  char *v6; // edi
  int v7; // ebx
  bool v8; // cc
  char v9; // bl
  char *v10; // ecx
  char result; // al

  v4 = a2;
  if ( a4 )
  {
    *a2 = 45;
    v4 = a2 + 1;
    v5 = -a1;
  }
  else
  {
    v5 = a1;
  }
  v6 = v4;
  do
  {
    v7 = v5 % a3;
    v8 = v5 % a3 <= 9;
    v5 /= a3;
    if ( v8 )
      v9 = v7 + 48;
    else
      v9 = v7 + 87;
    *v4++ = v9;
  }
  while ( v5 );
  *v4 = 0;
  v10 = v4 - 1;
  do
  {
    result = *v10;
    *v10 = *v6;
    *v6 = result;
    --v10;
    ++v6;
  }
  while ( v6 < v10 );
  return result;
}

/* ===== __ltoa ===== */
/* 62023794..620237BE  42 B */
char *__cdecl _ltoa(int Value, char *Buffer, int Radix)
{
  BOOL v3; // eax

  v3 = 0;
  if ( Radix == 10 )
    v3 = Value < 0;
  xtoa(Value, Buffer, Radix, v3);
  return Buffer;
}

/* ===== __ultoa ===== */
/* 620237BE..620237D9  27 B */
char *__cdecl _ultoa(unsigned int Value, char *Buffer, int Radix)
{
  xtoa(Value, Buffer, Radix, 0);
  return Buffer;
}

/* ===== __i64toa ===== */
/* 620237D9..6202380A  49 B */
char *__cdecl _i64toa(__int64 Value, char *Buffer, int Radix)
{
  BOOL v3; // eax

  v3 = 0;
  if ( Radix == 10 && SHIDWORD(Value) <= 0 )
    v3 = Value < 0;
  x64toa(Value, HIDWORD(Value), Buffer, Radix, v3);
  return Buffer;
}

/* ===== _x64toa@20 ===== */
/* 6202380A..62023890  134 B */
char *__stdcall x64toa(unsigned __int64 a1, char *a2, unsigned int a3, int a4)
{
  char *v4; // esi
  unsigned __int64 v5; // kr00_8
  unsigned __int64 v6; // rax
  char *v7; // esi
  char v8; // cl
  char *result; // eax
  char *v10; // [esp+1Ch] [ebp+10h]
  unsigned int v11; // [esp+24h] [ebp+18h]

  v4 = a2;
  if ( a4 )
  {
    *a2 = 45;
    v4 = a2 + 1;
    v5 = -(__int64)a1;
  }
  else
  {
    v5 = a1;
  }
  v10 = v4;
  do
  {
    v11 = v5 % a3;
    v6 = v5 / a3;
    v5 = v6;
    if ( v11 <= 9 )
      LOBYTE(v6) = v11 + 48;
    else
      LOBYTE(v6) = v11 + 87;
    *v4++ = v6;
  }
  while ( HIDWORD(v6) || (_DWORD)v5 );
  *v4 = 0;
  v7 = v4 - 1;
  do
  {
    v8 = *v7;
    *v7 = *v10;
    *v10 = v8;
    --v7;
    result = v10 + 1;
    v10 = result;
  }
  while ( result < v7 );
  return result;
}

/* ===== __ui64toa ===== */
/* 62023890..620238AB  27 B */
char *__cdecl _ui64toa(unsigned __int64 Value, char *Buffer, int Radix)
{
  x64toa(Value, Buffer, Radix, 0);
  return Buffer;
}

/* ===== __strcmpi ===== */
/* 620238B0..62023980  208 B */
int __cdecl _strcmpi(const char *String1, const char *String2)
{
  int result; // eax
  char v5; // t0
  int v6; // eax
  int v7; // ebx
  int v8; // ebx
  int v9; // [esp-4h] [ebp-14h]
  int v10; // [esp+0h] [ebp-10h]

  if ( dword_6203098C )
  {
    _InterlockedIncrement(&dword_62030B18);
    if ( dword_62030B14 > 0 )
    {
      _InterlockedDecrement(&dword_62030B18);
      _lock(19);
      v10 = 1;
    }
    else
    {
      v10 = 0;
    }
    v6 = 255;
    v7 = 0;
    while ( (_BYTE)v6 )
    {
      LOBYTE(v6) = *String2++;
      LOBYTE(v7) = *String1++;
      if ( (_BYTE)v6 != (_BYTE)v7 )
      {
        v9 = v6;
        v7 = tolower_0(v7);
        v6 = tolower_0(v9);
        if ( (_BYTE)v7 != (_BYTE)v6 )
        {
          v6 = -((unsigned __int8)v7 < (unsigned __int8)v6) - (((unsigned __int8)v7 < (unsigned __int8)v6) - 1);
          break;
        }
      }
    }
    v8 = v6;
    if ( v10 )
      _unlock(19);
    else
      _InterlockedDecrement(&dword_62030B18);
    return v8;
  }
  else
  {
    LOBYTE(result) = -1;
    while ( (_BYTE)result )
    {
      LOBYTE(result) = *String2++;
      BYTE1(result) = *String1++;
      if ( BYTE1(result) != (_BYTE)result )
      {
        v5 = BYTE1(result);
        BYTE1(result) = ((unsigned __int8)(result - 65) < 0x1Au ? 0x20 : 0) + result;
        LOBYTE(result) = ((unsigned __int8)(v5 - 65) < 0x1Au ? 0x20 : 0) + v5;
        if ( (_BYTE)result != BYTE1(result) )
        {
          LOBYTE(result) = -((unsigned __int8)result < BYTE1(result)) - (((unsigned __int8)result < BYTE1(result)) - 1);
          return (char)result;
        }
      }
    }
    return (char)result;
  }
}

/* ===== __strnicmp ===== */
/* 62023980..62023A81  257 B */
int __cdecl _strnicmp(const char *String1, const char *String2, size_t MaxCount)
{
  size_t v3; // ecx
  unsigned __int8 v6; // ah
  unsigned __int8 v7; // al
  bool v8; // cf
  unsigned int v9; // eax
  unsigned int v10; // ebx
  bool v11; // cf
  int v12; // ebx
  int v14; // [esp-8h] [ebp-18h]
  size_t v15; // [esp-4h] [ebp-14h]
  int v16; // [esp+0h] [ebp-10h]

  v3 = MaxCount;
  if ( MaxCount )
  {
    if ( dword_6203098C )
    {
      _InterlockedIncrement(&dword_62030B18);
      if ( dword_62030B14 > 0 )
      {
        _InterlockedDecrement(&dword_62030B18);
        _lock(19);
        v16 = 1;
        v3 = MaxCount;
      }
      else
      {
        v16 = 0;
      }
      v9 = 0;
      v10 = 0;
      do
      {
        LOBYTE(v9) = *String1;
        LOBYTE(v10) = *String2;
        if ( !v9 || !v10 )
          break;
        ++String1;
        ++String2;
        v15 = v3;
        v14 = v9;
        v10 = tolower_0(v10);
        v9 = tolower_0(v14);
        v11 = v9 < v10;
        if ( v9 != v10 )
          goto differ2;
        v3 = v15 - 1;
      }
      while ( v15 != 1 );
      v3 = 0;
      v11 = v9 < v10;
      if ( v9 == v10 )
        goto toend2;
differ2:
      v3 = -1;
      if ( !v11 )
        v3 = 1;
toend2:
      if ( v16 )
      {
        v12 = v3;
        _unlock(19);
        return v12;
      }
      else
      {
        _InterlockedDecrement(&dword_62030B18);
      }
    }
    else
    {
      do
      {
        v6 = *String1;
        v7 = *String2;
        if ( !*String1 || !v7 )
          break;
        ++String1;
        ++String2;
        if ( v6 >= 0x41u && v6 <= 0x5Au )
          v6 += 32;
        if ( v7 >= 0x41u && v7 <= 0x5Au )
          v7 += 32;
        v8 = v6 < v7;
        if ( v6 != v7 )
          goto differ;
        --v3;
      }
      while ( v3 );
      v3 = 0;
      v8 = v6 < v7;
      if ( v6 == v7 )
        return v3;
differ:
      v3 = -1;
      if ( !v8 )
        return 1;
    }
  }
  return v3;
}

/* ===== ___ld12mul ===== */
/* 62023A81..62023CA1  544 B */
int __cdecl __ld12mul(int a1, int a2)
{
  __int16 v4; // cx
  __int16 v5; // ax
  __int16 v6; // di
  int result; // eax
  int v8; // ecx
  int v9; // edi
  unsigned __int16 v10; // dx
  int v11; // eax
  int v12; // ebx
  int v13[3]; // [esp+Ch] [ebp-24h] BYREF
  int v14; // [esp+18h] [ebp-18h]
  int v15; // [esp+1Ch] [ebp-14h]
  int v16; // [esp+20h] [ebp-10h]
  unsigned __int16 *v17; // [esp+24h] [ebp-Ch]
  unsigned __int16 *v18; // [esp+28h] [ebp-8h]
  int *v19; // [esp+2Ch] [ebp-4h]
  int v20; // [esp+38h] [ebp+8h]
  int v21; // [esp+38h] [ebp+8h]
  int i; // [esp+3Ch] [ebp+Ch]

  v4 = *(_WORD *)(a2 + 10);
  v15 = 0;
  memset(v13, 0, sizeof(v13));
  v5 = *(_WORD *)(a1 + 10);
  v6 = v5 ^ v4;
  result = v5 & 0x7FFF;
  v8 = v4 & 0x7FFF;
  v9 = v6 & 0x8000;
  v10 = v8 + result;
  v20 = v8 + result;
  if ( (unsigned __int16)result < 0x7FFFu && (unsigned __int16)v8 < 0x7FFFu && v10 <= 0xBFFDu )
  {
    if ( v10 <= 0x3FBFu )
    {
      result = 0;
LABEL_16:
      *(_DWORD *)(a1 + 8) = 0;
      *(_DWORD *)(a1 + 4) = 0;
      *(_DWORD *)a1 = 0;
      return result;
    }
    if ( (_WORD)result || (++v20, (*(_DWORD *)(a1 + 8) & 0x7FFFFFFF) != 0) )
    {
      result = 0;
    }
    else
    {
      result = 0;
      if ( !*(_DWORD *)(a1 + 4) && !*(_DWORD *)a1 )
        goto LABEL_45;
    }
    if ( !(_WORD)v8 )
    {
      ++v20;
      if ( (*(_DWORD *)(a2 + 8) & 0x7FFFFFFF) == 0 && !*(_DWORD *)(a2 + 4) && !*(_DWORD *)a2 )
        goto LABEL_16;
    }
    v16 = 0;
    v19 = &v13[1];
    for ( i = 5; i > 0; --i )
    {
      v18 = (unsigned __int16 *)(a1 + 2 * v16);
      v17 = (unsigned __int16 *)(a2 + 8);
      v14 = i;
      do
      {
        if ( __addl(*(v19 - 1), *v17 * *v18, (unsigned int *)v19 - 1) )
          ++*(_WORD *)v19;
        ++v18;
        --v17;
        --v14;
      }
      while ( v14 );
      v19 = (int *)((char *)v19 + 2);
      ++v16;
    }
    v21 = v20 + 49154;
    if ( (__int16)v21 <= 0 )
      goto LABEL_49;
    do
    {
      if ( v13[2] < 0 )
        break;
      __shl_12(v13);
      v21 += 0xFFFF;
    }
    while ( (__int16)v21 > 0 );
    if ( (__int16)v21 <= 0 )
    {
LABEL_49:
      v21 += 0xFFFF;
      if ( (v21 & 0x8000u) != 0 )
      {
        v11 = -(__int16)v21;
        v21 -= (__int16)v21;
        v12 = v11;
        do
        {
          if ( (v13[0] & 1) != 0 )
            ++v15;
          __shr_12(v13);
          --v12;
        }
        while ( v12 );
        if ( v15 )
          LOBYTE(v13[0]) |= 1u;
      }
    }
    if ( LOWORD(v13[0]) > 0x8000u || (v13[0] & 0x1FFFF) == 0x18000 )
    {
      if ( *(int *)((char *)v13 + 2) == -1 )
      {
        *(int *)((char *)v13 + 2) = 0;
        if ( *(int *)((char *)&v13[1] + 2) == -1 )
        {
          *(int *)((char *)&v13[1] + 2) = 0;
          if ( HIWORD(v13[2]) == 0xFFFF )
          {
            ++v21;
            HIWORD(v13[2]) = 0x8000;
          }
          else
          {
            ++HIWORD(v13[2]);
          }
        }
        else
        {
          ++*(int *)((char *)&v13[1] + 2);
        }
      }
      else
      {
        ++*(int *)((char *)v13 + 2);
      }
    }
    result = v21;
    if ( (unsigned __int16)v21 < 0x7FFFu )
    {
      result = v9 | v21;
      *(_WORD *)a1 = HIWORD(v13[0]);
      *(_DWORD *)(a1 + 2) = v13[1];
      *(_DWORD *)(a1 + 6) = v13[2];
LABEL_45:
      *(_WORD *)(a1 + 10) = result;
      return result;
    }
  }
  *(_DWORD *)(a1 + 4) = 0;
  *(_DWORD *)a1 = 0;
  *(_DWORD *)(a1 + 8) = (_WORD)v9 != 0 ? -32768 : 2147450880;
  return result;
}

/* ===== ___multtenpow12 ===== */
/* 62023CA1..62023D1D  124 B */
void __cdecl __multtenpow12(_WORD *a1, int a2, int a3)
{
  int *v3; // ebx
  char v4; // al
  int v5; // eax
  int *v6; // esi
  _DWORD *v7; // esi
  __int64 v8; // [esp+4h] [ebp-Ch] BYREF
  int v9; // [esp+Ch] [ebp-4h]

  v3 = &dword_620302B8[-24];
  if ( a2 )
  {
    if ( a2 < 0 )
    {
      a2 = -a2;
      v3 = &dword_62030418[-24];
    }
    if ( !a3 )
      *a1 = 0;
    while ( a2 )
    {
      v4 = a2;
      v3 += 21;
      a2 >>= 3;
      v5 = v4 & 7;
      if ( v5 )
      {
        v6 = &v3[3 * v5];
        if ( *(_WORD *)v6 >= 0x8000u )
        {
          LODWORD(v8) = *v6;
          v7 = v6 + 1;
          HIDWORD(v8) = *v7;
          v9 = v7[1];
          --*(_DWORD *)((char *)&v8 + 2);
          v6 = (int *)&v8;
        }
        __ld12mul((int)a1, (int)v6);
      }
    }
  }
}

/* ===== __setmode_lk ===== */
/* 62023D76..62023DD7  97 B */
int __cdecl _setmode_lk(int a1, int a2)
{
  char *v2; // edx
  char v3; // cl
  char v4; // cl
  int v5; // eax

  v2 = (char *)(dword_62030B20[a1 >> 5] + 36 * (a1 & 0x1F) + 4);
  v3 = *v2;
  if ( a2 == 0x8000 )
  {
    v4 = v3 & 0x7F;
LABEL_5:
    v5 = -(*v2 < 0);
    *v2 = v4;
    LOWORD(v5) = v5 & 0xC000;
    return v5 + 0x8000;
  }
  if ( a2 == 0x4000 )
  {
    v4 = v3 | 0x80;
    goto LABEL_5;
  }
  *_errno() = 22;
  return -1;
}

/* ===== ___tzset ===== */
/* 62023DD7..62023E05  46 B */
void __tzset()
{
  if ( !dword_62030AF8 )
  {
    _lock(11);
    if ( !dword_62030AF8 )
    {
      _tzset_lk();
      ++dword_62030AF8;
    }
    _unlock(11);
  }
}

/* ===== __tzset ===== */
/* 62023E05..62023E1B  22 B */
void __cdecl _tzset()
{
  _lock(11);
  _tzset_lk();
  _unlock(11);
}

/* ===== __tzset_lk ===== */
/* 62023E1B..620240A2  647 B */
void _tzset_lk()
{
  char *v0; // eax
  const char *v1; // esi
  size_t v2; // eax
  char *v3; // eax
  const char *v4; // esi
  int v5; // ecx
  char v6; // al
  int v7; // eax
  int v8; // [esp+10h] [ebp-8h]
  BOOL UsedDefaultChar; // [esp+14h] [ebp-4h] BYREF

  v8 = 0;
  _lock(12);
  dword_620302A8 = -1;
  dword_62030298 = -1;
  dword_62030A40 = 0;
  v0 = getenv("TZ");
  v1 = v0;
  if ( !v0 )
  {
    _unlock(12);
    if ( GetTimeZoneInformation(&TimeZoneInformation) == -1 )
      return;
    dword_62030200 = 60 * TimeZoneInformation.Bias;
    dword_62030A40 = 1;
    if ( TimeZoneInformation.StandardDate.wMonth )
      dword_62030200 = 60 * TimeZoneInformation.StandardBias + 60 * TimeZoneInformation.Bias;
    if ( TimeZoneInformation.DaylightDate.wMonth && TimeZoneInformation.DaylightBias )
    {
      dword_62030204 = 1;
      dword_62030208 = 60 * (TimeZoneInformation.DaylightBias - TimeZoneInformation.StandardBias);
    }
    else
    {
      dword_62030204 = 0;
      dword_62030208 = 0;
    }
    if ( !WideCharToMultiByte(
            dword_6203099C,
            0x220u,
            TimeZoneInformation.StandardName,
            -1,
            lpMultiByteStr,
            63,
            0,
            &UsedDefaultChar)
      || UsedDefaultChar )
    {
      *lpMultiByteStr = 0;
    }
    else
    {
      lpMultiByteStr[63] = 0;
    }
    if ( WideCharToMultiByte(
           dword_6203099C,
           0x220u,
           TimeZoneInformation.DaylightName,
           -1,
           off_62030290,
           63,
           0,
           &UsedDefaultChar)
      && !UsedDefaultChar )
    {
      off_62030290[63] = 0;
      return;
    }
LABEL_41:
    *off_62030290 = 0;
    return;
  }
  if ( *v0 && (!dword_62030AF4 || strcmp(v0, dword_62030AF4)) )
  {
    sub_62017455(dword_62030AF4);
    v2 = strlen(v1);
    v3 = (char *)malloc(v2 + 1);
    dword_62030AF4 = v3;
    if ( v3 )
    {
      strcpy(v3, v1);
      _unlock(12);
      strncpy(lpMultiByteStr, v1, 3u);
      v4 = v1 + 3;
      lpMultiByteStr[3] = 0;
      if ( *v4 == 45 )
      {
        v8 = 1;
        ++v4;
      }
      v5 = 3600 * atol(v4);
      dword_62030200 = v5;
      while ( 1 )
      {
        v6 = *v4;
        if ( *v4 != 43 && (v6 < 48 || v6 > 57) )
          break;
        ++v4;
      }
      if ( *v4 == 58 )
      {
        v5 = 60 * atol(++v4) + dword_62030200;
        dword_62030200 = v5;
        while ( *v4 >= 48 && *v4 <= 57 )
          ++v4;
        if ( *v4 == 58 )
        {
          v5 = atol(++v4) + dword_62030200;
          dword_62030200 = v5;
          while ( *v4 >= 48 && *v4 <= 57 )
            ++v4;
        }
      }
      if ( v8 )
        dword_62030200 = -v5;
      v7 = *v4;
      dword_62030204 = v7;
      if ( v7 )
      {
        strncpy(off_62030290, v4, 3u);
        off_62030290[3] = 0;
        return;
      }
      goto LABEL_41;
    }
  }
  _unlock(12);
}

/* ===== __isindst_0 ===== */
/* 620240C3..6202426F  428 B */
BOOL __cdecl _isindst_0(_DWORD *a1)
{
  int v2; // eax
  int v3; // ecx
  int v4; // eax

  if ( !dword_62030204 )
    return 0;
  v2 = a1[5];
  if ( v2 != dword_62030298 || v2 != dword_620302A8 )
  {
    if ( dword_62030A40 )
    {
      if ( TimeZoneInformation.DaylightDate.wYear )
        cvtdate(
          1,
          0,
          v2,
          TimeZoneInformation.DaylightDate.wMonth,
          0,
          0,
          TimeZoneInformation.DaylightDate.wDay,
          TimeZoneInformation.DaylightDate.wHour,
          TimeZoneInformation.DaylightDate.wMinute,
          TimeZoneInformation.DaylightDate.wSecond,
          TimeZoneInformation.DaylightDate.wMilliseconds);
      else
        cvtdate(
          1,
          1,
          v2,
          TimeZoneInformation.DaylightDate.wMonth,
          TimeZoneInformation.DaylightDate.wDay,
          TimeZoneInformation.DaylightDate.wDayOfWeek,
          0,
          TimeZoneInformation.DaylightDate.wHour,
          TimeZoneInformation.DaylightDate.wMinute,
          TimeZoneInformation.DaylightDate.wSecond,
          TimeZoneInformation.DaylightDate.wMilliseconds);
      if ( TimeZoneInformation.StandardDate.wYear )
        cvtdate(
          0,
          0,
          a1[5],
          TimeZoneInformation.StandardDate.wMonth,
          0,
          0,
          TimeZoneInformation.StandardDate.wDay,
          TimeZoneInformation.StandardDate.wHour,
          TimeZoneInformation.StandardDate.wMinute,
          TimeZoneInformation.StandardDate.wSecond,
          TimeZoneInformation.StandardDate.wMilliseconds);
      else
        cvtdate(
          0,
          1,
          a1[5],
          TimeZoneInformation.StandardDate.wMonth,
          TimeZoneInformation.StandardDate.wDay,
          TimeZoneInformation.StandardDate.wDayOfWeek,
          0,
          TimeZoneInformation.StandardDate.wHour,
          TimeZoneInformation.StandardDate.wMinute,
          TimeZoneInformation.StandardDate.wSecond,
          TimeZoneInformation.StandardDate.wMilliseconds);
    }
    else
    {
      cvtdate(1, 1, v2, 4, 1, 0, 0, 2, 0, 0, 0);
      cvtdate(0, 1, a1[5], 10, 5, 0, 0, 2, 0, 0, 0);
    }
  }
  v3 = a1[7];
  if ( dword_6203029C < dword_620302AC )
  {
    if ( v3 >= dword_6203029C && v3 <= dword_620302AC )
    {
      if ( v3 > dword_6203029C && v3 < dword_620302AC )
        return 1;
      goto LABEL_24;
    }
    return 0;
  }
  if ( v3 < dword_620302AC || v3 > dword_6203029C )
    return 1;
  if ( v3 > dword_620302AC && v3 < dword_6203029C )
    return 0;
LABEL_24:
  v4 = 1000 * (*a1 + 60 * (a1[1] + 60 * a1[2]));
  if ( v3 == dword_6203029C )
    return v4 >= dword_620302A0;
  else
    return v4 < dword_620302B0;
}

/* ===== _cvtdate ===== */
/* 6202426F..620243AF  320 B */
int __cdecl cvtdate(int a1, int a2, int a3, int a4, int a5, int a6, int a7, int a8, int a9, int a10, int a11)
{
  int v12; // eax
  int v13; // ecx
  int v14; // edx
  int v15; // ecx
  int v16; // esi
  int v17; // ecx
  int result; // eax
  int v19; // eax
  bool v20; // sf
  int v21; // ecx
  int v22; // [esp+18h] [ebp+10h]

  if ( a2 == 1 )
  {
    v22 = a3 & 3;
    if ( (a3 & 3) != 0 )
      v12 = dword_620305A4[a4];
    else
      v12 = dword_62030570[a4];
    v13 = v12 + 1;
    v14 = (365 * a3 + ((a3 - 1) >> 2) + v12 + 1 - 25563) % 7;
    if ( v14 > a6 )
      v15 = a6 + 7 * a5 - v14 + v13;
    else
      v15 = v13 + a6 + 7 * a5 - v14 - 7;
    if ( a5 == 5 )
    {
      if ( v22 )
        v16 = dword_620305A8[a4];
      else
        v16 = dword_62030574[a4];
      if ( v15 > v16 )
        v15 -= 7;
    }
  }
  else
  {
    if ( (a3 & 3) != 0 )
      v17 = dword_620305A4[a4];
    else
      v17 = dword_62030570[a4];
    v15 = a7 + v17;
  }
  if ( a1 == 1 )
  {
    dword_6203029C = v15;
    dword_62030298 = a3;
    result = a11 + 1000 * (a10 + 60 * (a9 + 60 * a8));
    dword_620302A0 = result;
    return result;
  }
  dword_620302AC = v15;
  v19 = 1000 * (a10 + dword_62030208 + 60 * (a9 + 60 * a8));
  v20 = a11 + v19 < 0;
  result = a11 + v19;
  dword_620302B0 = result;
  if ( v20 )
  {
    result += 86400000;
    v21 = v15 - 1;
    dword_620302B0 = result;
LABEL_24:
    dword_620302AC = v21;
    goto LABEL_25;
  }
  if ( result >= 86400000 )
  {
    result -= 86400000;
    v21 = v15 + 1;
    dword_620302B0 = result;
    goto LABEL_24;
  }
LABEL_25:
  dword_620302A8 = a3;
  return result;
}

/* ===== ___crtGetLocaleInfoW ===== */
/* 620243AF..620244C2  275 B */
int __cdecl __crtGetLocaleInfoW(LCID Locale, LCTYPE LCType, LPWSTR lpLCData, int cchData, UINT CodePage)
{
  int v5; // eax
  int LocaleInfoA; // eax
  int v8; // eax
  void *v9; // esp
  int v10; // [esp-4h] [ebp-34h]
  CHAR v11[16]; // [esp+0h] [ebp-30h] BYREF
  CHAR *v12; // [esp+10h] [ebp-20h]
  int v13; // [esp+14h] [ebp-1Ch]
  CPPEH_RECORD ms_exc; // [esp+18h] [ebp-18h]

  v5 = dword_62030AFC;
  if ( !dword_62030AFC )
  {
    if ( GetLocaleInfoW(0, 1u, 0, 0) )
    {
      v10 = 1;
    }
    else
    {
      if ( !GetLocaleInfoA(0, 1u, 0, 0) )
        return 0;
      v10 = 2;
    }
    v5 = v10;
    dword_62030AFC = v10;
  }
  if ( v5 == 1 )
    return GetLocaleInfoW(Locale, LCType, lpLCData, cchData);
  if ( v5 != 2 )
    return 0;
  if ( !CodePage )
    CodePage = dword_6203099C;
  LocaleInfoA = GetLocaleInfoA(Locale, LCType, 0, 0);
  v13 = LocaleInfoA;
  if ( !LocaleInfoA )
    return 0;
  v8 = LocaleInfoA + 3;
  LOBYTE(v8) = v8 & 0xFC;
  v9 = alloca(v8);
  ms_exc.old_esp = (DWORD)v11;
  v12 = v11;
  ms_exc.registration.TryLevel = -1;
  if ( !v11 || !GetLocaleInfoA(Locale, LCType, v11, v13) )
    return 0;
  if ( cchData )
    return MultiByteToWideChar(CodePage, 1u, v11, -1, lpLCData, cchData);
  else
    return MultiByteToWideChar(CodePage, 1u, v11, -1, 0, 0);
}

/* ===== ___crtGetLocaleInfoA ===== */
/* 620244C2..620245E0  286 B */
int __cdecl __crtGetLocaleInfoA(LCID Locale, LCTYPE LCType, LPSTR lpLCData, int cchData, UINT CodePage)
{
  int v5; // eax
  int LocaleInfoW; // eax
  int v8; // eax
  void *v9; // esp
  int v10; // [esp-4h] [ebp-34h]
  WCHAR v11[8]; // [esp+0h] [ebp-30h] BYREF
  WCHAR *v12; // [esp+10h] [ebp-20h]
  int v13; // [esp+14h] [ebp-1Ch]
  CPPEH_RECORD ms_exc; // [esp+18h] [ebp-18h]

  v5 = dword_62030B00;
  if ( !dword_62030B00 )
  {
    if ( GetLocaleInfoW(0, 1u, 0, 0) )
    {
      v10 = 1;
    }
    else
    {
      if ( !GetLocaleInfoA(0, 1u, 0, 0) )
        return 0;
      v10 = 2;
    }
    v5 = v10;
    dword_62030B00 = v10;
  }
  if ( v5 == 2 )
    return GetLocaleInfoA(Locale, LCType, lpLCData, cchData);
  if ( v5 != 1 )
    return 0;
  if ( !CodePage )
    CodePage = dword_6203099C;
  LocaleInfoW = GetLocaleInfoW(Locale, LCType, 0, 0);
  v13 = LocaleInfoW;
  if ( !LocaleInfoW )
    return 0;
  v8 = 2 * LocaleInfoW + 3;
  LOBYTE(v8) = v8 & 0xFC;
  v9 = alloca(v8);
  ms_exc.old_esp = (DWORD)v11;
  v12 = v11;
  ms_exc.registration.TryLevel = -1;
  if ( !v11 || !GetLocaleInfoW(Locale, LCType, v11, v13) )
    return 0;
  if ( cchData )
    return WideCharToMultiByte(CodePage, 0x220u, v11, -1, lpLCData, cchData, 0, 0);
  else
    return WideCharToMultiByte(CodePage, 0x220u, v11, -1, 0, 0, 0, 0);
}

/* ===== _getenv ===== */
/* 62024601..6202467E  125 B */
char *__cdecl getenv(const char *VarName)
{
  const char **v1; // esi
  size_t v2; // edi

  v1 = (const char **)dword_620307AC;
  if ( dword_62031E84 )
  {
    if ( dword_620307AC || dword_620307B4 && !__wtomb_environ() && (v1 = (const char **)dword_620307AC) != 0 )
    {
      if ( VarName )
      {
        v2 = strlen(VarName);
        while ( *v1 )
        {
          if ( strlen(*v1) > v2
            && (*v1)[v2] == 61
            && !_mbsnbicoll((const unsigned __int8 *)*v1, (const unsigned __int8 *)VarName, v2) )
          {
            return (char *)&(*v1)[v2 + 1];
          }
          ++v1;
        }
      }
    }
  }
  return 0;
}

/* ===== __mbsnbicoll ===== */
/* 6202467E..620246BD  63 B */
int __cdecl _mbsnbicoll(const unsigned __int8 *Str1, const unsigned __int8 *Str2, size_t MaxCount)
{
  int v4; // eax

  if ( !MaxCount )
    return 0;
  v4 = __crtCompareStringA(dword_62030E64, 1u, (PCNZCH)Str1, MaxCount, (PCNZCH)Str2, MaxCount, CodePage);
  if ( v4 )
    return v4 - 2;
  else
    return 0x7FFFFFFF;
}

/* ===== ___wtomb_environ ===== */
/* 620246BD..6202472B  110 B */
int __wtomb_environ()
{
  int v0; // esi
  const WCHAR *v1; // eax
  size_t v2; // eax
  int v3; // ebp
  CHAR *v4; // eax
  char *Str; // [esp+10h] [ebp-4h]

  v0 = dword_620307B4;
  v1 = *(const WCHAR **)dword_620307B4;
  if ( !*(_DWORD *)dword_620307B4 )
    return 0;
  while ( 1 )
  {
    v2 = WideCharToMultiByte(1u, 0, v1, -1, 0, 0, 0, 0);
    v3 = v2;
    if ( !v2 )
      break;
    v4 = (CHAR *)malloc(v2);
    Str = v4;
    if ( !v4 || !WideCharToMultiByte(1u, 0, *(LPCWCH *)v0, -1, v4, v3, 0, 0) )
      break;
    __crtsetenv(Str, 0);
    v1 = *(const WCHAR **)(v0 + 4);
    v0 += 4;
    if ( !v1 )
      return 0;
  }
  return -1;
}

/* ===== ___crtCompareStringA ===== */
/* 6202472B..620249A8  637 B */
int __cdecl __crtCompareStringA(
        LCID Locale,
        DWORD dwCmpFlags,
        PCNZCH lpString1,
        int cchCount1,
        PCNZCH lpString2,
        int cchCount2,
        UINT CodePage)
{
  int v7; // esi
  BYTE *LeadByte; // eax
  unsigned __int8 v10; // dl
  BYTE *i; // eax
  unsigned __int8 v12; // dl
  int v13; // eax
  int v14; // eax
  void *v15; // esp
  int v16; // eax
  int v17; // esi
  int v18; // eax
  void *v19; // esp
  WCHAR v21[8]; // [esp+0h] [ebp-4Ch] BYREF
  struct _cpinfo CPInfo; // [esp+10h] [ebp-3Ch] BYREF
  WCHAR *v23; // [esp+24h] [ebp-28h]
  LPWSTR lpWideCharStr; // [esp+28h] [ebp-24h]
  int v25; // [esp+2Ch] [ebp-20h]
  int cchWideChar; // [esp+30h] [ebp-1Ch]
  CPPEH_RECORD ms_exc; // [esp+34h] [ebp-18h]

  if ( !dword_62030B04 )
  {
    if ( CompareStringW(0, 0, &String2, 1, &String2, 1) )
    {
      dword_62030B04 = 1;
    }
    else
    {
      if ( !CompareStringA(0, 0, String1, 1, String1, 1) )
        return 0;
      dword_62030B04 = 2;
    }
  }
  v7 = cchCount1;
  if ( cchCount1 > 0 )
    v7 = strncnt_0(lpString1, cchCount1);
  if ( cchCount2 > 0 )
    cchCount2 = strncnt_0(lpString2, cchCount2);
  if ( dword_62030B04 == 2 )
    return CompareStringA(Locale, dwCmpFlags, lpString1, v7, lpString2, cchCount2);
  if ( dword_62030B04 == 1 )
  {
    if ( !CodePage )
      CodePage = dword_6203099C;
    if ( !v7 || !cchCount2 )
    {
      if ( v7 == cchCount2 )
        return 2;
      if ( cchCount2 > 1 )
        return 1;
      if ( v7 > 1 )
        return 3;
      if ( !GetCPInfo(CodePage, &CPInfo) )
        return 0;
      if ( v7 > 0 )
      {
        if ( CPInfo.MaxCharSize >= 2 )
        {
          LeadByte = CPInfo.LeadByte;
          if ( CPInfo.LeadByte[0] )
          {
            while ( 1 )
            {
              v10 = LeadByte[1];
              if ( !v10 )
                break;
              if ( (unsigned int)*lpString1 >= *LeadByte && (unsigned int)*lpString1 <= v10 )
                return 2;
              LeadByte += 2;
              if ( !*LeadByte )
                return 3;
            }
          }
        }
        return 3;
      }
      if ( cchCount2 > 0 )
      {
        if ( CPInfo.MaxCharSize >= 2 )
        {
          for ( i = CPInfo.LeadByte; *i; i += 2 )
          {
            v12 = i[1];
            if ( !v12 )
              break;
            if ( (unsigned int)*lpString2 >= *i && (unsigned int)*lpString2 <= v12 )
              return 2;
          }
        }
        return 1;
      }
    }
    v13 = MultiByteToWideChar(CodePage, 9u, lpString1, v7, 0, 0);
    cchWideChar = v13;
    if ( v13 )
    {
      v14 = 2 * v13 + 3;
      LOBYTE(v14) = v14 & 0xFC;
      v15 = alloca(v14);
      ms_exc.old_esp = (DWORD)v21;
      lpWideCharStr = v21;
      ms_exc.registration.TryLevel = -1;
      if ( v21 )
      {
        if ( MultiByteToWideChar(CodePage, 1u, lpString1, v7, lpWideCharStr, cchWideChar) )
        {
          v16 = MultiByteToWideChar(CodePage, 9u, lpString2, cchCount2, 0, 0);
          v17 = v16;
          v25 = v16;
          if ( v16 )
          {
            v18 = 2 * v16 + 3;
            LOBYTE(v18) = v18 & 0xFC;
            v19 = alloca(v18);
            ms_exc.old_esp = (DWORD)v21;
            v23 = v21;
            ms_exc.registration.TryLevel = -1;
            if ( v21 )
            {
              if ( MultiByteToWideChar(CodePage, 1u, lpString2, cchCount2, v21, v17) )
                return CompareStringW(Locale, dwCmpFlags, lpWideCharStr, cchWideChar, v21, v17);
            }
          }
        }
      }
    }
  }
  return 0;
}

/* ===== _strncnt_0 ===== */
/* 620249A8..620249D3  43 B */
_BYTE *__cdecl strncnt_0(_BYTE *a1, int a2)
{
  _BYTE *v2; // eax
  int v3; // ecx

  v2 = a1;
  v3 = a2 - 1;
  if ( a2 )
  {
    do
    {
      if ( !*v2 )
        break;
      ++v2;
    }
    while ( v3-- );
  }
  if ( *v2 )
    return (_BYTE *)a2;
  else
    return (_BYTE *)(v2 - a1);
}

/* ===== ___crtsetenv ===== */
/* 620249D3..62024B5A  391 B */
int __cdecl __crtsetenv(char *Str, int a2)
{
  unsigned __int8 *v2; // eax
  unsigned __int8 *v3; // esi
  void *v4; // eax
  BOOL v5; // ebx
  _DWORD *v7; // eax
  _DWORD *v8; // eax
  _DWORD *v9; // edi
  int v10; // eax
  int v11; // esi
  _DWORD *v12; // edi
  void *v13; // eax
  size_t v14; // eax
  char *v15; // eax
  CHAR *v16; // esi
  unsigned __int8 *v17; // eax
  void *v18; // [esp-4h] [ebp-18h]
  unsigned __int8 *v19; // [esp+Ch] [ebp-8h]
  void *lpMem; // [esp+10h] [ebp-4h]

  if ( !Str )
    return -1;
  v2 = _mbschr((const unsigned __int8 *)Str, 0x3Du);
  v3 = v2;
  v19 = v2;
  if ( !v2 || Str == (char *)v2 )
    return -1;
  v4 = dword_620307AC;
  v5 = v3[1] == 0;
  if ( dword_620307AC == (LPVOID)dword_620307B0 )
  {
    v4 = (void *)copy_environ(dword_620307AC);
    dword_620307AC = v4;
  }
  if ( !v4 )
  {
    if ( a2 && dword_620307B4 )
    {
      if ( __wtomb_environ() )
        return -1;
    }
    else
    {
      if ( v5 )
        return 0;
      v7 = malloc(4u);
      dword_620307AC = v7;
      if ( !v7 )
        return -1;
      *v7 = 0;
      if ( !dword_620307B4 )
      {
        v8 = malloc(4u);
        dword_620307B4 = (int)v8;
        if ( !v8 )
          return -1;
        *v8 = 0;
      }
    }
  }
  v9 = dword_620307AC;
  lpMem = dword_620307AC;
  v10 = findenv((unsigned __int8 *)Str, v3 - (unsigned __int8 *)Str);
  v11 = v10;
  if ( v10 >= 0 && *v9 )
  {
    if ( !v5 )
    {
      v9[v10] = Str;
      goto LABEL_31;
    }
    v18 = (void *)v9[v10];
    v12 = &v9[v10];
    sub_62017455(v18);
    while ( *v12 )
    {
      ++v11;
      *v12 = v12[1];
      ++v12;
    }
    v13 = sub_62019BC7(lpMem, 4 * v11);
    if ( !v13 )
    {
LABEL_31:
      if ( a2 )
      {
        v14 = strlen(Str);
        v15 = (char *)malloc(v14 + 2);
        v16 = v15;
        if ( v15 )
        {
          strcpy(v15, Str);
          v17 = &v19[v16 - Str];
          *v17 = 0;
          SetEnvironmentVariableA(v16, !v5 ? (LPCSTR)v17 + 1 : 0);
          sub_62017455(v16);
        }
      }
      return 0;
    }
LABEL_30:
    dword_620307AC = v13;
    goto LABEL_31;
  }
  if ( !v5 )
  {
    if ( v10 < 0 )
      v11 = -v10;
    v13 = sub_62019BC7(v9, 4 * v11 + 8);
    if ( !v13 )
      return -1;
    *((_DWORD *)v13 + v11) = Str;
    *((_DWORD *)v13 + v11 + 1) = 0;
    goto LABEL_30;
  }
  return 0;
}

/* ===== _findenv ===== */
/* 62024B5A..62024BB2  88 B */
int __cdecl findenv(unsigned __int8 *Str1, size_t MaxCount)
{
  char *v2; // esi
  const unsigned __int8 *v3; // eax
  char v4; // al

  v2 = (char *)dword_620307AC;
  v3 = *(const unsigned __int8 **)dword_620307AC;
  if ( !*(_DWORD *)dword_620307AC )
    return -((v2 - (_BYTE *)dword_620307AC) >> 2);
  while ( 1 )
  {
    if ( !_mbsnbicoll(Str1, v3, MaxCount) )
    {
      v4 = *(_BYTE *)(*(_DWORD *)v2 + MaxCount);
      if ( v4 == 61 || !v4 )
        break;
    }
    v3 = (const unsigned __int8 *)*((_DWORD *)v2 + 1);
    v2 += 4;
    if ( !v3 )
      return -((v2 - (_BYTE *)dword_620307AC) >> 2);
  }
  return (v2 - (_BYTE *)dword_620307AC) >> 2;
}

/* ===== _copy_environ ===== */
/* 62024BB2..62024C19  103 B */
_DWORD *__cdecl copy_environ(_DWORD *a1)
{
  int v1; // ecx
  int *v3; // eax
  int v4; // edx
  _DWORD *v5; // esi
  _DWORD *v6; // ebp
  const char *v7; // eax
  const char **v8; // ebx

  v1 = 0;
  if ( !a1 )
    return 0;
  v3 = a1 + 1;
  if ( *a1 )
  {
    do
    {
      v4 = *v3;
      ++v1;
      ++v3;
    }
    while ( v4 );
  }
  v5 = malloc(4 * v1 + 4);
  v6 = v5;
  if ( !v5 )
    _amsg_exit(9u);
  v7 = (const char *)*a1;
  v8 = (const char **)a1;
  while ( v7 )
  {
    ++v8;
    *v5 = _strdup(v7);
    v7 = *v8;
    ++v5;
  }
  *v5 = 0;
  return v6;
}

/* ===== __mbschr ===== */
/* 62024C19..62024CB0  151 B */
unsigned __int8 *__cdecl _mbschr(const unsigned __int8 *Str, unsigned int C)
{
  const unsigned __int8 *i; // esi
  unsigned __int16 v4; // bx
  unsigned __int8 v5; // al

  if ( !dword_62030C5C )
    return (unsigned __int8 *)strchr((const char *)Str, C);
  _lock(25);
  for ( i = Str; ; ++i )
  {
    v4 = *i;
    if ( !*i )
      break;
    if ( (byte_62030D61[(unsigned __int8)v4] & 4) != 0 )
    {
      v5 = *++i;
      if ( !v5 )
      {
        _unlock(25);
        return 0;
      }
      if ( C == (v5 | (v4 << 8)) )
      {
        _unlock(25);
        return (unsigned __int8 *)(i - 1);
      }
    }
    else if ( C == *i )
    {
      break;
    }
  }
  _unlock(25);
  return v4 == C ? (unsigned __int8 *)i : 0;
}

/* ===== __strdup ===== */
/* 62024CB0..62024CDB  43 B */
char *__cdecl _strdup(const char *Source)
{
  size_t v1; // eax
  char *v2; // eax

  if ( Source && (v1 = strlen(Source), (v2 = (char *)malloc(v1 + 1)) != 0) )
    return strcpy(v2, Source);
  else
    return 0;
}

/* ===== mmioInstallIOProcA ===== */
/* 62024CE0..62024CE6  6 B */
// attributes: thunk
LPMMIOPROC __stdcall mmioInstallIOProcA(FOURCC fccIOProc, LPMMIOPROC pIOProc, DWORD dwFlags)
{
  return __imp_mmioInstallIOProcA(fccIOProc, pIOProc, dwFlags);
}

/* ===== mmioRead ===== */
/* 62024CE6..62024CEC  6 B */
// attributes: thunk
LONG __stdcall mmioRead(HMMIO hmmio, HPSTR pch, LONG cch)
{
  return __imp_mmioRead(hmmio, pch, cch);
}

/* ===== mmioClose ===== */
/* 62024CEC..62024CF2  6 B */
// attributes: thunk
MMRESULT __stdcall mmioClose(HMMIO hmmio, UINT fuClose)
{
  return __imp_mmioClose(hmmio, fuClose);
}

/* ===== mmioSeek ===== */
/* 62024CF2..62024CF8  6 B */
// attributes: thunk
LONG __stdcall mmioSeek(HMMIO hmmio, LONG lOffset, int iOrigin)
{
  return __imp_mmioSeek(hmmio, lOffset, iOrigin);
}

/* ===== mmioSendMessage ===== */
/* 62024CF8..62024CFE  6 B */
// attributes: thunk
LRESULT __stdcall mmioSendMessage(HMMIO hmmio, UINT uMsg, LPARAM lParam1, LPARAM lParam2)
{
  return __imp_mmioSendMessage(hmmio, uMsg, lParam1, lParam2);
}

/* ===== mmioOpenA ===== */
/* 62024CFE..62024D04  6 B */
// attributes: thunk
HMMIO __stdcall mmioOpenA(LPSTR pszFileName, LPMMIOINFO pmmioinfo, DWORD fdwOpen)
{
  return __imp_mmioOpenA(pszFileName, pmmioinfo, fdwOpen);
}

/* ===== timeEndPeriod ===== */
/* 62024D04..62024D0A  6 B */
// attributes: thunk
MMRESULT __stdcall timeEndPeriod(UINT uPeriod)
{
  return __imp_timeEndPeriod(uPeriod);
}

/* ===== timeSetEvent ===== */
/* 62024D0A..62024D10  6 B */
// attributes: thunk
MMRESULT __stdcall timeSetEvent(UINT uDelay, UINT uResolution, LPTIMECALLBACK fptc, DWORD_PTR dwUser, UINT fuEvent)
{
  return __imp_timeSetEvent(uDelay, uResolution, fptc, dwUser, fuEvent);
}

/* ===== timeBeginPeriod ===== */
/* 62024D10..62024D16  6 B */
// attributes: thunk
MMRESULT __stdcall timeBeginPeriod(UINT uPeriod)
{
  return __imp_timeBeginPeriod(uPeriod);
}

/* ===== timeGetDevCaps ===== */
/* 62024D16..62024D1C  6 B */
// attributes: thunk
MMRESULT __stdcall timeGetDevCaps(LPTIMECAPS ptc, UINT cbtc)
{
  return __imp_timeGetDevCaps(ptc, cbtc);
}

/* ===== timeKillEvent ===== */
/* 62024D1C..62024D22  6 B */
// attributes: thunk
MMRESULT __stdcall timeKillEvent(UINT uTimerID)
{
  return __imp_timeKillEvent(uTimerID);
}

/* ===== timeGetTime ===== */
/* 62024D22..62024D28  6 B */
// attributes: thunk
DWORD __stdcall timeGetTime()
{
  return __imp_timeGetTime();
}

/* ===== lstrcpynA ===== */
/* 62024D28..62024D2E  6 B */
// attributes: thunk
LPSTR __stdcall lstrcpynA(LPSTR lpString1, LPCSTR lpString2, int iMaxLength)
{
  return __imp_lstrcpynA(lpString1, lpString2, iMaxLength);
}

/* ===== IsBadWritePtr ===== */
/* 62024D2E..62024D34  6 B */
// attributes: thunk
BOOL __stdcall IsBadWritePtr(LPVOID lp, UINT_PTR ucb)
{
  return __imp_IsBadWritePtr(lp, ucb);
}

/* ===== InitializeCriticalSection ===== */
/* 62024D34..62024D3A  6 B */
// attributes: thunk
void __stdcall InitializeCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
{
  __imp_InitializeCriticalSection(lpCriticalSection);
}

/* ===== DeleteCriticalSection ===== */
/* 62024D3A..62024D40  6 B */
// attributes: thunk
void __stdcall DeleteCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
{
  __imp_DeleteCriticalSection(lpCriticalSection);
}

/* ===== lstrlenA ===== */
/* 62024D40..62024D46  6 B */
// attributes: thunk
int __stdcall lstrlenA(LPCSTR lpString)
{
  return __imp_lstrlenA(lpString);
}

/* ===== CloseHandle ===== */
/* 62024D46..62024D4C  6 B */
// attributes: thunk
BOOL __stdcall CloseHandle(HANDLE hObject)
{
  return __imp_CloseHandle(hObject);
}

/* ===== ReadFile ===== */
/* 62024D4C..62024D52  6 B */
// attributes: thunk
BOOL __stdcall ReadFile(
        HANDLE hFile,
        LPVOID lpBuffer,
        DWORD nNumberOfBytesToRead,
        LPDWORD lpNumberOfBytesRead,
        LPOVERLAPPED lpOverlapped)
{
  return __imp_ReadFile(hFile, lpBuffer, nNumberOfBytesToRead, lpNumberOfBytesRead, lpOverlapped);
}

/* ===== CreateFileA ===== */
/* 62024D52..62024D58  6 B */
// attributes: thunk
HANDLE __stdcall CreateFileA(
        LPCSTR lpFileName,
        DWORD dwDesiredAccess,
        DWORD dwShareMode,
        LPSECURITY_ATTRIBUTES lpSecurityAttributes,
        DWORD dwCreationDisposition,
        DWORD dwFlagsAndAttributes,
        HANDLE hTemplateFile)
{
  return __imp_CreateFileA(
           lpFileName,
           dwDesiredAccess,
           dwShareMode,
           lpSecurityAttributes,
           dwCreationDisposition,
           dwFlagsAndAttributes,
           hTemplateFile);
}

/* ===== SetFilePointer ===== */
/* 62024D58..62024D5E  6 B */
// attributes: thunk
DWORD __stdcall SetFilePointer(HANDLE hFile, LONG lDistanceToMove, PLONG lpDistanceToMoveHigh, DWORD dwMoveMethod)
{
  return __imp_SetFilePointer(hFile, lDistanceToMove, lpDistanceToMoveHigh, dwMoveMethod);
}

/* ===== LeaveCriticalSection ===== */
/* 62024D5E..62024D64  6 B */
// attributes: thunk
void __stdcall LeaveCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
{
  __imp_LeaveCriticalSection(lpCriticalSection);
}

/* ===== EnterCriticalSection ===== */
/* 62024D64..62024D6A  6 B */
// attributes: thunk
void __stdcall EnterCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
{
  __imp_EnterCriticalSection(lpCriticalSection);
}

/* ===== InterlockedIncrement ===== */
/* 62024D6A..62024D70  6 B */
// attributes: thunk
LONG __stdcall InterlockedIncrement(volatile LONG *lpAddend)
{
  return __imp_InterlockedIncrement(lpAddend);
}

/* ===== InterlockedDecrement ===== */
/* 62024D70..62024D76  6 B */
// attributes: thunk
LONG __stdcall InterlockedDecrement(volatile LONG *lpAddend)
{
  return __imp_InterlockedDecrement(lpAddend);
}

/* ===== SetEndOfFile ===== */
/* 62024D76..62024D7C  6 B */
// attributes: thunk
BOOL __stdcall SetEndOfFile(HANDLE hFile)
{
  return __imp_SetEndOfFile(hFile);
}

/* ===== lstrcatA ===== */
/* 62024D7C..62024D82  6 B */
// attributes: thunk
LPSTR __stdcall lstrcatA(LPSTR lpString1, LPCSTR lpString2)
{
  return __imp_lstrcatA(lpString1, lpString2);
}

/* ===== GetModuleFileNameA ===== */
/* 62024D82..62024D88  6 B */
// attributes: thunk
DWORD __stdcall GetModuleFileNameA(HMODULE hModule, LPSTR lpFilename, DWORD nSize)
{
  return __imp_GetModuleFileNameA(hModule, lpFilename, nSize);
}

/* ===== WriteFile ===== */
/* 62024D88..62024D8E  6 B */
// attributes: thunk
BOOL __stdcall WriteFile(
        HANDLE hFile,
        LPCVOID lpBuffer,
        DWORD nNumberOfBytesToWrite,
        LPDWORD lpNumberOfBytesWritten,
        LPOVERLAPPED lpOverlapped)
{
  return __imp_WriteFile(hFile, lpBuffer, nNumberOfBytesToWrite, lpNumberOfBytesWritten, lpOverlapped);
}

/* ===== FlushFileBuffers ===== */
/* 62024D8E..62024D94  6 B */
// attributes: thunk
BOOL __stdcall FlushFileBuffers(HANDLE hFile)
{
  return __imp_FlushFileBuffers(hFile);
}

/* ===== CreateEventA ===== */
/* 62024D94..62024D9A  6 B */
// attributes: thunk
HANDLE __stdcall CreateEventA(
        LPSECURITY_ATTRIBUTES lpEventAttributes,
        BOOL bManualReset,
        BOOL bInitialState,
        LPCSTR lpName)
{
  return __imp_CreateEventA(lpEventAttributes, bManualReset, bInitialState, lpName);
}

/* ===== WaitForSingleObject ===== */
/* 62024D9A..62024DA0  6 B */
// attributes: thunk
DWORD __stdcall WaitForSingleObject(HANDLE hHandle, DWORD dwMilliseconds)
{
  return __imp_WaitForSingleObject(hHandle, dwMilliseconds);
}

/* ===== SetEvent ===== */
/* 62024DA0..62024DA6  6 B */
// attributes: thunk
BOOL __stdcall SetEvent(HANDLE hEvent)
{
  return __imp_SetEvent(hEvent);
}

/* ===== WaitForMultipleObjects ===== */
/* 62024DA6..62024DAC  6 B */
// attributes: thunk
DWORD __stdcall WaitForMultipleObjects(DWORD nCount, const HANDLE *lpHandles, BOOL bWaitAll, DWORD dwMilliseconds)
{
  return __imp_WaitForMultipleObjects(nCount, lpHandles, bWaitAll, dwMilliseconds);
}

/* ===== QueryPerformanceFrequency ===== */
/* 62024DAC..62024DB2  6 B */
// attributes: thunk
BOOL __stdcall QueryPerformanceFrequency(LARGE_INTEGER *lpFrequency)
{
  return __imp_QueryPerformanceFrequency(lpFrequency);
}

/* ===== QueryPerformanceCounter ===== */
/* 62024DB2..62024DB8  6 B */
// attributes: thunk
BOOL __stdcall QueryPerformanceCounter(LARGE_INTEGER *lpPerformanceCount)
{
  return __imp_QueryPerformanceCounter(lpPerformanceCount);
}

/* ===== SetThreadAffinityMask ===== */
/* 62024DB8..62024DBE  6 B */
// attributes: thunk
DWORD_PTR __stdcall SetThreadAffinityMask(HANDLE hThread, DWORD_PTR dwThreadAffinityMask)
{
  return __imp_SetThreadAffinityMask(hThread, dwThreadAffinityMask);
}

/* ===== GetCurrentThread_0 ===== */
/* 62024DBE..62024DC4  6 B */
// attributes: thunk
HANDLE __stdcall GetCurrentThread_0()
{
  return GetCurrentThread();
}

/* ===== GetProcessAffinityMask ===== */
/* 62024DC4..62024DCA  6 B */
// attributes: thunk
BOOL __stdcall GetProcessAffinityMask(
        HANDLE hProcess,
        PDWORD_PTR lpProcessAffinityMask,
        PDWORD_PTR lpSystemAffinityMask)
{
  return __imp_GetProcessAffinityMask(hProcess, lpProcessAffinityMask, lpSystemAffinityMask);
}

/* ===== GetCurrentProcess ===== */
/* 62024DCA..62024DD0  6 B */
// attributes: thunk
HANDLE __stdcall GetCurrentProcess()
{
  return __imp_GetCurrentProcess();
}

/* ===== GetSystemInfo ===== */
/* 62024DD0..62024DD6  6 B */
// attributes: thunk
void __stdcall GetSystemInfo(LPSYSTEM_INFO lpSystemInfo)
{
  __imp_GetSystemInfo(lpSystemInfo);
}

/* ===== OutputDebugStringA ===== */
/* 62024DD6..62024DDC  6 B */
// attributes: thunk
void __stdcall OutputDebugStringA(LPCSTR lpOutputString)
{
  __imp_OutputDebugStringA(lpOutputString);
}

/* ===== Sleep ===== */
/* 62024DDC..62024DE2  6 B */
// attributes: thunk
void __stdcall Sleep(DWORD dwMilliseconds)
{
  __imp_Sleep(dwMilliseconds);
}

/* ===== InterlockedExchange ===== */
/* 62024DE2..62024DE8  6 B */
// attributes: thunk
LONG __stdcall InterlockedExchange(volatile LONG *Target, LONG Value)
{
  return __imp_InterlockedExchange(Target, Value);
}

/* ===== RtlUnwind ===== */
/* 62024DE8..62024DEE  6 B */
// attributes: thunk
void __stdcall RtlUnwind(PVOID TargetFrame, PVOID TargetIp, PEXCEPTION_RECORD ExceptionRecord, PVOID ReturnValue)
{
  __imp_RtlUnwind(TargetFrame, TargetIp, ExceptionRecord, ReturnValue);
}

/* ===== HeapFree ===== */
/* 62024DEE..62024DF4  6 B */
// attributes: thunk
BOOL __stdcall HeapFree(HANDLE hHeap, DWORD dwFlags, LPVOID lpMem)
{
  return __imp_HeapFree(hHeap, dwFlags, lpMem);
}

/* ===== GetLastError ===== */
/* 62024DF4..62024DFA  6 B */
// attributes: thunk
DWORD __stdcall GetLastError()
{
  return __imp_GetLastError();
}

/* ===== CreateThread ===== */
/* 62024DFA..62024E00  6 B */
// attributes: thunk
HANDLE __stdcall CreateThread(
        LPSECURITY_ATTRIBUTES lpThreadAttributes,
        SIZE_T dwStackSize,
        LPTHREAD_START_ROUTINE lpStartAddress,
        LPVOID lpParameter,
        DWORD dwCreationFlags,
        LPDWORD lpThreadId)
{
  return __imp_CreateThread(lpThreadAttributes, dwStackSize, lpStartAddress, lpParameter, dwCreationFlags, lpThreadId);
}

/* ===== GetCurrentThreadId_0 ===== */
/* 62024E00..62024E06  6 B */
// attributes: thunk
DWORD __stdcall GetCurrentThreadId_0()
{
  return GetCurrentThreadId();
}

/* ===== TlsSetValue ===== */
/* 62024E06..62024E0C  6 B */
// attributes: thunk
BOOL __stdcall TlsSetValue(DWORD dwTlsIndex, LPVOID lpTlsValue)
{
  return __imp_TlsSetValue(dwTlsIndex, lpTlsValue);
}

/* ===== ExitThread ===== */
/* 62024E0C..62024E12  6 B */
// attributes: thunk
void __stdcall __noreturn ExitThread(DWORD dwExitCode)
{
  __imp_ExitThread(dwExitCode);
}

/* ===== HeapAlloc ===== */
/* 62024E12..62024E18  6 B */
// attributes: thunk
LPVOID __stdcall HeapAlloc(HANDLE hHeap, DWORD dwFlags, SIZE_T dwBytes)
{
  return __imp_HeapAlloc(hHeap, dwFlags, dwBytes);
}

/* ===== ExitProcess ===== */
/* 62024E18..62024E1E  6 B */
// attributes: thunk
void __stdcall __noreturn ExitProcess(UINT uExitCode)
{
  __imp_ExitProcess(uExitCode);
}

/* ===== TerminateProcess ===== */
/* 62024E1E..62024E24  6 B */
// attributes: thunk
BOOL __stdcall TerminateProcess(HANDLE hProcess, UINT uExitCode)
{
  return __imp_TerminateProcess(hProcess, uExitCode);
}

/* ===== GetCommandLineA ===== */
/* 62024E24..62024E2A  6 B */
// attributes: thunk
LPSTR __stdcall GetCommandLineA()
{
  return __imp_GetCommandLineA();
}

/* ===== GetVersion ===== */
/* 62024E2A..62024E30  6 B */
// attributes: thunk
DWORD __stdcall GetVersion()
{
  return __imp_GetVersion();
}

/* ===== RaiseException ===== */
/* 62024E30..62024E36  6 B */
// attributes: thunk
void __stdcall RaiseException(
        DWORD dwExceptionCode,
        DWORD dwExceptionFlags,
        DWORD nNumberOfArguments,
        const ULONG_PTR *lpArguments)
{
  __imp_RaiseException(dwExceptionCode, dwExceptionFlags, nNumberOfArguments, lpArguments);
}

/* ===== TlsAlloc ===== */
/* 62024E36..62024E3C  6 B */
// attributes: thunk
DWORD __stdcall TlsAlloc()
{
  return __imp_TlsAlloc();
}

/* ===== TlsFree ===== */
/* 62024E3C..62024E42  6 B */
// attributes: thunk
BOOL __stdcall TlsFree(DWORD dwTlsIndex)
{
  return __imp_TlsFree(dwTlsIndex);
}

/* ===== SetLastError ===== */
/* 62024E42..62024E48  6 B */
// attributes: thunk
void __stdcall SetLastError(DWORD dwErrCode)
{
  __imp_SetLastError(dwErrCode);
}

/* ===== TlsGetValue ===== */
/* 62024E48..62024E4E  6 B */
// attributes: thunk
LPVOID __stdcall TlsGetValue(DWORD dwTlsIndex)
{
  return __imp_TlsGetValue(dwTlsIndex);
}

/* ===== HeapReAlloc ===== */
/* 62024E4E..62024E54  6 B */
// attributes: thunk
LPVOID __stdcall HeapReAlloc(HANDLE hHeap, DWORD dwFlags, LPVOID lpMem, SIZE_T dwBytes)
{
  return __imp_HeapReAlloc(hHeap, dwFlags, lpMem, dwBytes);
}

/* ===== HeapSize ===== */
/* 62024E54..62024E5A  6 B */
// attributes: thunk
SIZE_T __stdcall HeapSize(HANDLE hHeap, DWORD dwFlags, LPCVOID lpMem)
{
  return __imp_HeapSize(hHeap, dwFlags, lpMem);
}

/* ===== FatalAppExitA ===== */
/* 62024E5A..62024E60  6 B */
// attributes: thunk
void __stdcall __noreturn FatalAppExitA(UINT uAction, LPCSTR lpMessageText)
{
  __imp_FatalAppExitA(uAction, lpMessageText);
}

/* ===== GetCPInfo ===== */
/* 62024E60..62024E66  6 B */
// attributes: thunk
BOOL __stdcall GetCPInfo(UINT CodePage, LPCPINFO lpCPInfo)
{
  return __imp_GetCPInfo(CodePage, lpCPInfo);
}

/* ===== GetACP ===== */
/* 62024E66..62024E6C  6 B */
// attributes: thunk
UINT __stdcall GetACP()
{
  return __imp_GetACP();
}

/* ===== GetOEMCP ===== */
/* 62024E6C..62024E72  6 B */
// attributes: thunk
UINT __stdcall GetOEMCP()
{
  return __imp_GetOEMCP();
}

/* ===== GetModuleHandleA ===== */
/* 62024E72..62024E78  6 B */
// attributes: thunk
HMODULE __stdcall GetModuleHandleA(LPCSTR lpModuleName)
{
  return __imp_GetModuleHandleA(lpModuleName);
}

/* ===== GetEnvironmentVariableA ===== */
/* 62024E78..62024E7E  6 B */
// attributes: thunk
DWORD __stdcall GetEnvironmentVariableA(LPCSTR lpName, LPSTR lpBuffer, DWORD nSize)
{
  return __imp_GetEnvironmentVariableA(lpName, lpBuffer, nSize);
}

/* ===== GetVersionExA ===== */
/* 62024E7E..62024E84  6 B */
// attributes: thunk
BOOL __stdcall GetVersionExA(LPOSVERSIONINFOA lpVersionInformation)
{
  return __imp_GetVersionExA(lpVersionInformation);
}

/* ===== HeapDestroy ===== */
/* 62024E84..62024E8A  6 B */
// attributes: thunk
BOOL __stdcall HeapDestroy(HANDLE hHeap)
{
  return __imp_HeapDestroy(hHeap);
}

/* ===== HeapCreate ===== */
/* 62024E8A..62024E90  6 B */
// attributes: thunk
HANDLE __stdcall HeapCreate(DWORD flOptions, SIZE_T dwInitialSize, SIZE_T dwMaximumSize)
{
  return __imp_HeapCreate(flOptions, dwInitialSize, dwMaximumSize);
}

/* ===== VirtualFree ===== */
/* 62024E90..62024E96  6 B */
// attributes: thunk
BOOL __stdcall VirtualFree(LPVOID lpAddress, SIZE_T dwSize, DWORD dwFreeType)
{
  return __imp_VirtualFree(lpAddress, dwSize, dwFreeType);
}

/* ===== VirtualAlloc ===== */
/* 62024E96..62024E9C  6 B */
// attributes: thunk
LPVOID __stdcall VirtualAlloc(LPVOID lpAddress, SIZE_T dwSize, DWORD flAllocationType, DWORD flProtect)
{
  return __imp_VirtualAlloc(lpAddress, dwSize, flAllocationType, flProtect);
}

/* ===== UnhandledExceptionFilter ===== */
/* 62024E9C..62024EA2  6 B */
// attributes: thunk
LONG __stdcall UnhandledExceptionFilter(struct _EXCEPTION_POINTERS *ExceptionInfo)
{
  return __imp_UnhandledExceptionFilter(ExceptionInfo);
}

/* ===== GetProcAddress ===== */
/* 62024EA2..62024EA8  6 B */
// attributes: thunk
FARPROC __stdcall GetProcAddress(HMODULE hModule, LPCSTR lpProcName)
{
  return __imp_GetProcAddress(hModule, lpProcName);
}

/* ===== SetHandleCount ===== */
/* 62024EA8..62024EAE  6 B */
// attributes: thunk
UINT __stdcall SetHandleCount(UINT uNumber)
{
  return __imp_SetHandleCount(uNumber);
}

/* ===== GetStdHandle ===== */
/* 62024EAE..62024EB4  6 B */
// attributes: thunk
HANDLE __stdcall GetStdHandle(DWORD nStdHandle)
{
  return __imp_GetStdHandle(nStdHandle);
}

/* ===== GetFileType ===== */
/* 62024EB4..62024EBA  6 B */
// attributes: thunk
DWORD __stdcall GetFileType(HANDLE hFile)
{
  return __imp_GetFileType(hFile);
}

/* ===== GetStartupInfoA ===== */
/* 62024EBA..62024EC0  6 B */
// attributes: thunk
void __stdcall GetStartupInfoA(LPSTARTUPINFOA lpStartupInfo)
{
  __imp_GetStartupInfoA(lpStartupInfo);
}

/* ===== FreeEnvironmentStringsA ===== */
/* 62024EC0..62024EC6  6 B */
// attributes: thunk
BOOL __stdcall FreeEnvironmentStringsA(LPCH penv)
{
  return __imp_FreeEnvironmentStringsA(penv);
}

/* ===== FreeEnvironmentStringsW ===== */
/* 62024EC6..62024ECC  6 B */
// attributes: thunk
BOOL __stdcall FreeEnvironmentStringsW(LPWCH penv)
{
  return __imp_FreeEnvironmentStringsW(penv);
}

/* ===== WideCharToMultiByte ===== */
/* 62024ECC..62024ED2  6 B */
// attributes: thunk
int __stdcall WideCharToMultiByte(
        UINT CodePage,
        DWORD dwFlags,
        LPCWCH lpWideCharStr,
        int cchWideChar,
        LPSTR lpMultiByteStr,
        int cbMultiByte,
        LPCCH lpDefaultChar,
        LPBOOL lpUsedDefaultChar)
{
  return __imp_WideCharToMultiByte(
           CodePage,
           dwFlags,
           lpWideCharStr,
           cchWideChar,
           lpMultiByteStr,
           cbMultiByte,
           lpDefaultChar,
           lpUsedDefaultChar);
}

/* ===== GetEnvironmentStrings ===== */
/* 62024ED2..62024ED8  6 B */
// attributes: thunk
LPCH __stdcall GetEnvironmentStrings()
{
  return __imp_GetEnvironmentStrings();
}

/* ===== GetEnvironmentStringsW ===== */
/* 62024ED8..62024EDE  6 B */
// attributes: thunk
LPWCH __stdcall GetEnvironmentStringsW()
{
  return __imp_GetEnvironmentStringsW();
}

/* ===== SetUnhandledExceptionFilter ===== */
/* 62024EDE..62024EE4  6 B */
// attributes: thunk
LPTOP_LEVEL_EXCEPTION_FILTER __stdcall SetUnhandledExceptionFilter(LPTOP_LEVEL_EXCEPTION_FILTER lpTopLevelExceptionFilter)
{
  return __imp_SetUnhandledExceptionFilter(lpTopLevelExceptionFilter);
}

/* ===== IsBadReadPtr ===== */
/* 62024EE4..62024EEA  6 B */
// attributes: thunk
BOOL __stdcall IsBadReadPtr(const void *lp, UINT_PTR ucb)
{
  return __imp_IsBadReadPtr(lp, ucb);
}

/* ===== IsBadCodePtr ===== */
/* 62024EEA..62024EF0  6 B */
// attributes: thunk
BOOL __stdcall IsBadCodePtr(FARPROC lpfn)
{
  return __imp_IsBadCodePtr(lpfn);
}

/* ===== MultiByteToWideChar ===== */
/* 62024EF0..62024EF6  6 B */
// attributes: thunk
int __stdcall MultiByteToWideChar(
        UINT CodePage,
        DWORD dwFlags,
        LPCCH lpMultiByteStr,
        int cbMultiByte,
        LPWSTR lpWideCharStr,
        int cchWideChar)
{
  return __imp_MultiByteToWideChar(CodePage, dwFlags, lpMultiByteStr, cbMultiByte, lpWideCharStr, cchWideChar);
}

/* ===== GetStringTypeA ===== */
/* 62024EF6..62024EFC  6 B */
// attributes: thunk
BOOL __stdcall GetStringTypeA(LCID Locale, DWORD dwInfoType, LPCSTR lpSrcStr, int cchSrc, LPWORD lpCharType)
{
  return __imp_GetStringTypeA(Locale, dwInfoType, lpSrcStr, cchSrc, lpCharType);
}

/* ===== GetStringTypeW ===== */
/* 62024EFC..62024F02  6 B */
// attributes: thunk
BOOL __stdcall GetStringTypeW(DWORD dwInfoType, LPCWCH lpSrcStr, int cchSrc, LPWORD lpCharType)
{
  return __imp_GetStringTypeW(dwInfoType, lpSrcStr, cchSrc, lpCharType);
}

/* ===== LCMapStringA ===== */
/* 62024F02..62024F08  6 B */
// attributes: thunk
int __stdcall LCMapStringA(LCID Locale, DWORD dwMapFlags, LPCSTR lpSrcStr, int cchSrc, LPSTR lpDestStr, int cchDest)
{
  return __imp_LCMapStringA(Locale, dwMapFlags, lpSrcStr, cchSrc, lpDestStr, cchDest);
}

/* ===== LCMapStringW ===== */
/* 62024F08..62024F0E  6 B */
// attributes: thunk
int __stdcall LCMapStringW(LCID Locale, DWORD dwMapFlags, LPCWSTR lpSrcStr, int cchSrc, LPWSTR lpDestStr, int cchDest)
{
  return __imp_LCMapStringW(Locale, dwMapFlags, lpSrcStr, cchSrc, lpDestStr, cchDest);
}

/* ===== SetStdHandle ===== */
/* 62024F0E..62024F14  6 B */
// attributes: thunk
BOOL __stdcall SetStdHandle(DWORD nStdHandle, HANDLE hHandle)
{
  return __imp_SetStdHandle(nStdHandle, hHandle);
}

/* ===== LoadLibraryA ===== */
/* 62024F14..62024F1A  6 B */
// attributes: thunk
HMODULE __stdcall LoadLibraryA(LPCSTR lpLibFileName)
{
  return __imp_LoadLibraryA(lpLibFileName);
}

/* ===== SetConsoleCtrlHandler ===== */
/* 62024F1A..62024F20  6 B */
// attributes: thunk
BOOL __stdcall SetConsoleCtrlHandler(PHANDLER_ROUTINE HandlerRoutine, BOOL Add)
{
  return __imp_SetConsoleCtrlHandler(HandlerRoutine, Add);
}

/* ===== IsValidLocale ===== */
/* 62024F20..62024F26  6 B */
// attributes: thunk
BOOL __stdcall IsValidLocale(LCID Locale, DWORD dwFlags)
{
  return __imp_IsValidLocale(Locale, dwFlags);
}

/* ===== IsValidCodePage ===== */
/* 62024F26..62024F2C  6 B */
// attributes: thunk
BOOL __stdcall IsValidCodePage(UINT CodePage)
{
  return __imp_IsValidCodePage(CodePage);
}

/* ===== GetLocaleInfoA ===== */
/* 62024F2C..62024F32  6 B */
// attributes: thunk
int __stdcall GetLocaleInfoA(LCID Locale, LCTYPE LCType, LPSTR lpLCData, int cchData)
{
  return __imp_GetLocaleInfoA(Locale, LCType, lpLCData, cchData);
}

/* ===== EnumSystemLocalesA ===== */
/* 62024F32..62024F38  6 B */
// attributes: thunk
BOOL __stdcall EnumSystemLocalesA(LOCALE_ENUMPROCA lpLocaleEnumProc, DWORD dwFlags)
{
  return __imp_EnumSystemLocalesA(lpLocaleEnumProc, dwFlags);
}

/* ===== GetUserDefaultLCID ===== */
/* 62024F38..62024F3E  6 B */
// attributes: thunk
LCID __stdcall GetUserDefaultLCID()
{
  return __imp_GetUserDefaultLCID();
}

/* ===== GetTimeZoneInformation ===== */
/* 62024F3E..62024F44  6 B */
// attributes: thunk
DWORD __stdcall GetTimeZoneInformation(LPTIME_ZONE_INFORMATION lpTimeZoneInformation)
{
  return __imp_GetTimeZoneInformation(lpTimeZoneInformation);
}

/* ===== GetLocaleInfoW ===== */
/* 62024F44..62024F4A  6 B */
// attributes: thunk
int __stdcall GetLocaleInfoW(LCID Locale, LCTYPE LCType, LPWSTR lpLCData, int cchData)
{
  return __imp_GetLocaleInfoW(Locale, LCType, lpLCData, cchData);
}

/* ===== CompareStringA ===== */
/* 62024F4A..62024F50  6 B */
// attributes: thunk
int __stdcall CompareStringA(
        LCID Locale,
        DWORD dwCmpFlags,
        PCNZCH lpString1,
        int cchCount1,
        PCNZCH lpString2,
        int cchCount2)
{
  return __imp_CompareStringA(Locale, dwCmpFlags, lpString1, cchCount1, lpString2, cchCount2);
}

/* ===== CompareStringW ===== */
/* 62024F50..62024F56  6 B */
// attributes: thunk
int __stdcall CompareStringW(
        LCID Locale,
        DWORD dwCmpFlags,
        PCNZWCH lpString1,
        int cchCount1,
        PCNZWCH lpString2,
        int cchCount2)
{
  return __imp_CompareStringW(Locale, dwCmpFlags, lpString1, cchCount1, lpString2, cchCount2);
}

/* ===== SetEnvironmentVariableA ===== */
/* 62024F56..62024F5C  6 B */
// attributes: thunk
BOOL __stdcall SetEnvironmentVariableA(LPCSTR lpName, LPCSTR lpValue)
{
  return __imp_SetEnvironmentVariableA(lpName, lpValue);
}

/* ===== __fileno ===== */
/* 62024F5C..62024F64  8 B */
int __cdecl _fileno(FILE *Stream)
{
  return Stream->_file;
}
