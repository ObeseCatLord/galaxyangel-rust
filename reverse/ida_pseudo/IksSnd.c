
/* ===== ?SetLastError@CDS@@ABEXH@Z ===== */
/* 62041000..6204100A  10 B */
void __thiscall CDS::SetLastError(CDS *this, int a2)
{
  *((_DWORD *)this + 1) = a2;
}

/* ===== ??4CDS@@QAEAAV0@ABV0@@Z ===== */
/* 62041010..6204101F  15 B */
_DWORD *__thiscall CDS::operator=(_DWORD *this, int a2)
{
  _DWORD *result; // eax

  result = this;
  this[1] = *(_DWORD *)(a2 + 4);
  return result;
}

/* ===== ?GetLastError@CDS@@QBEKXZ ===== */
/* 62041020..62041024  4 B */
unsigned int __thiscall CDS::GetLastError(CDS *this)
{
  return *((_DWORD *)this + 1);
}

/* ===== sub_62041030 ===== */
/* 62041030..62041090  96 B */
_DWORD *__thiscall sub_62041030(_DWORD *this)
{
  *this = 0;
  this[1] = 0;
  this[3] = 0;
  this[4] = 0;
  this[7] = 0;
  this[8] = 0;
  CMem::CMem((CMem *)(this + 39));
  CMem::CMem((CMem *)(this + 44));
  return this;
}

/* ===== sub_62041090 ===== */
/* 62041090..62041513  1155 B */
int __thiscall sub_62041090(HMMIO *this, LPSTR pszFileName, int a3)
{
  HMMIO v4; // eax
  HMMIO v5; // ebp
  _DWORD *v7; // edi
  unsigned __int16 v8; // ax
  unsigned __int16 *v9; // ebx
  DWORD dwDataOffset; // eax
  bool v11; // zf
  DWORD cksize; // ecx
  DWORD v13; // ecx
  __int16 v14; // ax
  HMMIO v15; // edx
  unsigned __int16 v16; // ax
  DWORD v17; // ebx
  DWORD v18; // eax
  HMMIO v19; // eax
  HACMSTREAM v20; // edx
  HMMIO v21; // edx
  DWORD v22; // [esp-4h] [ebp-98h]
  char pch[4]; // [esp+10h] [ebp-84h] BYREF
  int v24; // [esp+14h] [ebp-80h]
  DWORD pdwOutputBytes; // [esp+18h] [ebp-7Ch] BYREF
  LONG lOffset; // [esp+1Ch] [ebp-78h]
  HMMIO v27; // [esp+20h] [ebp-74h]
  struct _MMCKINFO v28; // [esp+24h] [ebp-70h] BYREF
  _MMCKINFO pmmcki; // [esp+38h] [ebp-5Ch] BYREF
  struct _MMCKINFO v30; // [esp+4Ch] [ebp-48h] BYREF
  struct _MMCKINFO v31; // [esp+60h] [ebp-34h] BYREF
  _BYTE v32[20]; // [esp+74h] [ebp-20h] BYREF
  int v33; // [esp+90h] [ebp-4h]

  if ( *this )
    sub_62041530();
  v4 = mmioOpenA(pszFileName, 0, 0);
  v5 = v4;
  v27 = v4;
  v33 = 0;
  if ( !v4 )
    return 1091174657;
  mmioSeek(v4, 0, 0);
  pmmcki.ckid = 0;
  pmmcki.cksize = 0;
  pmmcki.fccType = 1163280727;
  pmmcki.dwDataOffset = 0;
  pmmcki.dwFlags = 0;
  if ( mmioDescend(v5, &pmmcki, 0, 0x20u) )
  {
    mmioClose(v5, 0);
    return 1091174658;
  }
  else
  {
    memset(&v30.cksize, 0, 16);
    v30.ckid = 544501094;
    if ( mmioDescend(v5, &v30, &pmmcki, 0x10u) )
    {
      mmioClose(v5, 0);
      return 1091174659;
    }
    else
    {
      v7 = this + 9;
      if ( mmioRead(v5, (HPSTR)this + 36, 18) == 18 )
      {
        CMem::CMem((CMem *)v32);
        v8 = *((_WORD *)this + 26);
        LOBYTE(v33) = 1;
        v9 = (unsigned __int16 *)CMem::Alloc((CMem *)v32, v8 + 18);
        *(_DWORD *)v9 = *v7;
        *((_DWORD *)v9 + 1) = this[10];
        *((_DWORD *)v9 + 2) = this[11];
        *((_DWORD *)v9 + 3) = this[12];
        v9[8] = *((_WORD *)this + 26);
        mmioRead(v5, (HPSTR)v9 + 18, *((unsigned __int16 *)this + 26));
        mmioAscend(v5, &v30, 0);
        memset(&v31.cksize, 0, 16);
        v31.ckid = 1952670054;
        v24 = 0;
        *(_DWORD *)pch = 0;
        lOffset = mmioSeek(v5, 0, 1);
        if ( mmioDescend(v5, &v31, &pmmcki, 0x10u) )
        {
          mmioSeek(v5, lOffset, 0);
        }
        else
        {
          v24 = 1;
          mmioRead(v5, pch, 4);
          mmioAscend(v5, &v31, 0);
        }
        memset(&v28.cksize, 0, 16);
        v28.ckid = 1635017060;
        if ( mmioDescend(v5, &v28, &pmmcki, 0x10u) )
        {
          LOBYTE(v33) = 0;
          CMem::~CMem((CMem *)v32);
          mmioClose(v5, 0);
          return 1091174661;
        }
        else
        {
          dwDataOffset = v28.dwDataOffset;
          v11 = v24 == 0;
          this[3] = (HMMIO)v28.dwDataOffset;
          if ( v11 )
          {
            cksize = v28.cksize;
          }
          else if ( *(_WORD *)v7 == 17 )
          {
            dwDataOffset = v28.dwDataOffset;
            cksize = *((unsigned __int16 *)this + 24) * (((unsigned int)v9[9] + *(_DWORD *)pch - 1) / v9[9]);
          }
          else
          {
            cksize = (*(_DWORD *)pch * *((unsigned __int16 *)this + 19) * (unsigned int)*((unsigned __int16 *)this + 25)
                    + 7) >> 3;
          }
          v13 = dwDataOffset + cksize;
          this[4] = (HMMIO)v13;
          this[6] = (HMMIO)(v13 - 1000 * dwDataOffset / (unsigned int)this[11]);
          mmioAscend(v5, &v28, 0);
          mmioAscend(v5, &pmmcki, 0);
          mmioSeek(v5, (LONG)this[3], 0);
          *(HMMIO *)((char *)this + 54) = 0;
          *(HMMIO *)((char *)this + 58) = 0;
          *(HMMIO *)((char *)this + 62) = 0;
          *(HMMIO *)((char *)this + 66) = 0;
          *((_WORD *)this + 35) = 0;
          *(HMMIO *)((char *)this + 54) = (HMMIO)*v7;
          *(HMMIO *)((char *)this + 58) = this[10];
          *(HMMIO *)((char *)this + 62) = this[11];
          *(HMMIO *)((char *)this + 66) = this[12];
          *((_WORD *)this + 35) = *((_WORD *)this + 26);
          *((_WORD *)this + 27) = 1;
          if ( a3 )
            v14 = 1;
          else
            v14 = *((_WORD *)this + 19);
          v15 = this[10];
          *((_WORD *)this + 28) = v14;
          v16 = 2 * v14;
          *((_WORD *)this + 33) = v16;
          *(HMMIO *)((char *)this + 58) = v15;
          *((_WORD *)this + 34) = 16;
          *(HMMIO *)((char *)this + 62) = (HMMIO)((_DWORD)v15 * v16);
          if ( acmStreamOpen((LPHACMSTREAM)this + 1, 0, (LPWAVEFORMATEX)v9, (LPWAVEFORMATEX)this + 3, 0, 0, 0, 4u) )
          {
            LOBYTE(v33) = 0;
            CMem::~CMem((CMem *)v32);
            mmioClose(v5, 0);
            return 1091174660;
          }
          else
          {
            v17 = 2 * *(_DWORD *)((char *)this + 62);
            acmStreamSize((HACMSTREAM)this[1], v17, &pdwOutputBytes, 1u);
            memset(this + 18, 0, 0x54u);
            v18 = pdwOutputBytes;
            v22 = pdwOutputBytes;
            this[18] = (HMMIO)84;
            this[22] = (HMMIO)v18;
            this[21] = (HMMIO)CMem::Alloc((CMem *)(this + 39), v22);
            this[26] = (HMMIO)v17;
            v19 = (HMMIO)CMem::Alloc((CMem *)(this + 44), v17);
            v20 = (HACMSTREAM)this[1];
            this[25] = v19;
            if ( acmStreamPrepareHeader(v20, (LPACMSTREAMHEADER)(this + 18), 0) )
            {
              acmStreamClose((HACMSTREAM)this[1], 0);
              LOBYTE(v33) = 0;
              CMem::~CMem((CMem *)v32);
              mmioClose(v5, 0);
              return 1091174661;
            }
            else
            {
              v21 = this[3];
              this[5] = (HMMIO)pdwOutputBytes;
              v27 = 0;
              *this = v5;
              this[2] = v21;
              LOBYTE(v33) = 0;
              CMem::~CMem((CMem *)v32);
              return 0;
            }
          }
        }
      }
      else
      {
        mmioClose(v5, 0);
        return 1091174660;
      }
    }
  }
}

/* ===== sub_62041530 ===== */
/* 62041530..62041575  69 B */
int __thiscall sub_62041530(int this)
{
  if ( *(_DWORD *)this )
  {
    acmStreamUnprepareHeader(*(HACMSTREAM *)(this + 4), (LPACMSTREAMHEADER)(this + 72), 0);
    acmStreamClose(*(HACMSTREAM *)(this + 4), 0);
    mmioClose(*(HMMIO *)this, 0);
    *(_DWORD *)this = 0;
    *(_DWORD *)(this + 28) = 0;
    *(_DWORD *)(this + 32) = 0;
  }
  return 0;
}

/* ===== sub_62041580 ===== */
/* 62041580..620415AB  43 B */
DWORD __thiscall sub_62041580(HACMSTREAM *this)
{
  DWORD result; // eax
  bool v2; // zf
  DWORD pdwOutputBytes; // [esp+0h] [ebp-4h] BYREF

  pdwOutputBytes = (DWORD)this;
  result = 0;
  v2 = *this == 0;
  pdwOutputBytes = 0;
  if ( !v2 )
  {
    acmStreamSize(this[1], (char *)this[4] - (char *)this[3], &pdwOutputBytes, 0);
    return pdwOutputBytes;
  }
  return result;
}

/* ===== sub_620415B0 ===== */
/* 620415B0..620415DE  46 B */
LONG __thiscall sub_620415B0(HMMIO *this)
{
  HMMIO v2; // ecx
  LONG result; // eax
  LONG v4; // [esp-8h] [ebp-Ch]

  v2 = *this;
  if ( !v2 )
    return -1;
  v4 = (LONG)this[3];
  this[2] = (HMMIO)v4;
  result = mmioSeek(v2, v4, 0);
  this[7] = 0;
  this[8] = 0;
  return result;
}

/* ===== sub_620415E0 ===== */
/* 620415E0..620417E2  514 B */
int __thiscall sub_620415E0(int this, char *a2, DWORD pdwOutputBytes, unsigned int *a4)
{
  DWORD v4; // eax
  unsigned int *v7; // edi
  const void *v8; // esi
  DWORD v9; // ebp
  unsigned int v10; // eax
  unsigned int v11; // ecx
  signed int v12; // eax
  LONG v13; // ecx
  LONG v14; // eax
  DWORD v15; // ecx
  unsigned int v16; // eax
  int v17; // [esp+10h] [ebp-4h]

  v4 = pdwOutputBytes;
  if ( pdwOutputBytes )
  {
    if ( !*(_DWORD *)this )
      return -1;
    v7 = a4;
    pdwOutputBytes = 0;
    v17 = 2 * v4;
    *a4 = 0;
    v8 = *(const void **)(this + 28);
    v9 = v4;
    if ( v8 )
    {
      v10 = *(_DWORD *)(this + 32);
      if ( v9 < v10 )
        v10 = v9;
      qmemcpy(a2, v8, v10);
      v11 = *(_DWORD *)(this + 32) - v10;
      *(_DWORD *)(this + 32) = v11;
      if ( v11 )
        *(_DWORD *)(this + 28) += v10;
      else
        *(_DWORD *)(this + 28) = 0;
      v9 -= v10;
      *a4 = v10;
      if ( !v9 )
        return *(_DWORD *)(this + 8) == *(_DWORD *)(this + 16) && !*(_DWORD *)(this + 28);
      do
      {
        v7 = a4;
LABEL_17:
        if ( *(_DWORD *)(this + 8) == *(_DWORD *)(this + 16) )
          break;
        acmStreamSize(*(HACMSTREAM *)(this + 4), v17 - *v7, &pdwOutputBytes, 1u);
        v12 = pdwOutputBytes;
        if ( pdwOutputBytes > *(_DWORD *)(this + 20) || !pdwOutputBytes )
        {
          v12 = *(_DWORD *)(this + 20);
          pdwOutputBytes = v12;
        }
        v13 = *(_DWORD *)(this + 8);
        if ( v12 >= *(_DWORD *)(this + 16) - v13 )
          pdwOutputBytes = *(_DWORD *)(this + 16) - v13;
        mmioSeek(*(HMMIO *)this, v13, 0);
        v14 = mmioRead(*(HMMIO *)this, *(HPSTR *)(this + 84), pdwOutputBytes);
        if ( v14 < 0 )
          return -3;
        if ( v14 )
        {
          if ( *(_DWORD *)(this + 16) == *(_DWORD *)(this + 8)
            && (*(_WORD *)(this + 50) != 8 ? 0 : 0x80) == *(_BYTE *)(*(_DWORD *)(this + 84) + v14 - 1) )
          {
            while ( 1 )
              --v14;
          }
          *(_DWORD *)(this + 88) = v14;
          if ( acmStreamConvert(*(HACMSTREAM *)(this + 4), (LPACMSTREAMHEADER)(this + 72), 0) )
            return 1091174913;
          *(_DWORD *)(this + 8) += *(_DWORD *)(this + 92);
        }
        v15 = *(_DWORD *)(this + 108);
        if ( v9 >= v15 )
        {
          v16 = *(_DWORD *)(this + 108);
          *(_DWORD *)(this + 28) = 0;
          *(_DWORD *)(this + 32) = 0;
        }
        else
        {
          v16 = v9;
          *(_DWORD *)(this + 28) = v9 + *(_DWORD *)(this + 100);
          *(_DWORD *)(this + 32) = v15 - v9;
        }
        qmemcpy(&a2[*v7], *(const void **)(this + 100), v16);
        v9 -= v16;
        *a4 += v16;
      }
      while ( v9 );
    }
    else if ( v4 )
    {
      goto LABEL_17;
    }
    if ( *(_DWORD *)(this + 8) == *(_DWORD *)(this + 16) && !*(_DWORD *)(this + 28) )
      return 1;
  }
  return 0;
}

/* ===== sub_620417F0 ===== */
/* 620417F0..62041899  169 B */
_DWORD *__thiscall sub_620417F0(_DWORD *this)
{
  _DWORD *v2; // eax
  int v3; // ecx
  int v4; // eax
  char v6; // [esp+Fh] [ebp-15h]
  int v8; // [esp+14h] [ebp-10h]

  *this = 0;
  this[1] = 0;
  this[2] = 0;
  this[4] = 0;
  this[5] = 0;
  *((_BYTE *)this + 60) = v6;
  v2 = (_DWORD *)sub_620460E0(0x10u);
  this[16] = v2;
  v3 = 2;
  do
  {
    if ( v2 )
    {
      *v2 = this;
      v2[1] = v8;
    }
    v2 += 2;
    --v3;
  }
  while ( v3 );
  v4 = this[16] + 16;
  this[17] = v4;
  this[18] = v4;
  sub_62041030(this + 19);
  this[74] = 0;
  *((_BYTE *)this + 292) = v6;
  this[75] = 0;
  this[76] = 0;
  return this;
}

/* ===== sub_620418A0 ===== */
/* 620418A0..62041974  212 B */
int __thiscall sub_620418A0(char *this)
{
  int v2; // eax
  int v3; // eax
  _BYTE *v4; // ecx
  char v5; // al
  int result; // eax

  v2 = *(_DWORD *)this;
  if ( (*(_DWORD *)this & 1) != 0 )
  {
    BYTE1(v2) &= ~1u;
    *(_DWORD *)this = v2;
    sub_62042910();
  }
  v3 = *((_DWORD *)this + 74);
  if ( v3 )
  {
    v4 = (_BYTE *)(v3 - 1);
    v5 = *(_BYTE *)(v3 - 1);
    if ( !v5 || v5 == -1 )
      sub_62046130(v4);
    else
      *v4 = v5 - 1;
  }
  *((_DWORD *)this + 74) = 0;
  *((_DWORD *)this + 75) = 0;
  *((_DWORD *)this + 76) = 0;
  if ( *((_DWORD *)this + 19) )
    sub_62041530((int)(this + 76));
  CMem::~CMem((CMem *)(this + 252));
  CMem::~CMem((CMem *)(this + 232));
  result = sub_62046130(*((LPVOID *)this + 16));
  *((_DWORD *)this + 16) = 0;
  *((_DWORD *)this + 17) = 0;
  *((_DWORD *)this + 18) = 0;
  return result;
}

/* ===== sub_62041980 ===== */
/* 62041980..620419E0  96 B */
void __thiscall sub_62041980(_DWORD *this)
{
  if ( *this )
    sub_62041530((int)this);
  CMem::~CMem((CMem *)(this + 44));
  CMem::~CMem((CMem *)(this + 39));
}

/* ===== sub_620419E0 ===== */
/* 620419E0..62041E64  1156 B */
int __thiscall sub_620419E0(_DWORD *this, int a2, char a3, LPSTR pszFileName, int a5, int a6, int a7)
{
  CHAR *v8; // eax
  unsigned int v9; // edx
  bool v10; // zf
  int v11; // edi
  DWORD v13; // edi
  HMMIO v14; // edx
  _DWORD *v15; // ebp
  int v16; // eax
  int v17; // edi
  int v18; // eax
  HMMIO v19; // edx
  int v20; // eax
  int v21; // edi
  int v22; // eax
  int v23; // eax
  int v24; // ebx
  int v25; // eax
  unsigned int v26; // ecx
  int v27; // eax
  int v28; // edi
  _DWORD *v29; // eax
  int v30; // edi
  int v31; // ebx
  int v32; // eax
  int v33; // eax
  int v34; // ebp
  char v35; // al
  unsigned int v36; // eax
  int v37; // edx
  char *v38; // ebp
  int v39; // esi
  unsigned int v40; // ebx
  unsigned int v41; // eax
  int v42; // edi
  int *v43; // eax
  int *v44; // eax
  int v45; // ecx
  int v46; // edx
  int *v47; // esi
  int v48; // ecx
  char v49; // al
  DWORD v50; // [esp+30h] [ebp-1Ch]
  int v51; // [esp+30h] [ebp-1Ch]
  int v52; // [esp+34h] [ebp-18h] BYREF
  _DWORD v53[2]; // [esp+38h] [ebp-14h] BYREF
  int v54; // [esp+48h] [ebp-4h]
  int v55; // [esp+50h] [ebp+4h]

  v8 = pszFileName;
  v9 = *this & 0xFFFFFFFE;
  v54 = 0;
  v10 = pszFileName == 0;
  *this = v9;
  if ( v10 )
    v8 = (CHAR *)&dword_62053214;
  v11 = sub_62041090((HMMIO *)this + 19, v8, a7);
  if ( v11 )
  {
    v54 = -1;
    std::string::_Tidy(1);
    return v11;
  }
  v13 = *(_DWORD *)((char *)this + 138);
  v50 = sub_62041580((HACMSTREAM *)this + 19);
  if ( v50 > v13 )
  {
    v19 = (HMMIO)*this;
    v15 = this + 15;
    BYTE1(v19) = BYTE1(*this) & 0xFD;
    v50 = v13;
    *this = v19;
    v20 = this[16];
    if ( v20 && (unsigned int)((this[17] - v20) >> 3) >= 2 )
    {
      if ( (unsigned int)sub_62045010(this + 15) > 2 )
        sub_62045540(this[16] + 16, this[17]);
    }
    else
    {
      v21 = this[17];
      v22 = sub_62045010(this + 15);
      sub_620452F0(v21, 2 - v22, v53);
    }
  }
  else
  {
    v14 = (HMMIO)*this;
    v15 = this + 15;
    BYTE1(v14) = BYTE1(*this) | 2;
    *this = v14;
    v16 = this[16];
    if ( v16 && (this[17] - v16) >> 3 )
    {
      if ( (unsigned int)sub_62045010(this + 15) > 1 )
        sub_62045540(this[16] + 8, this[17]);
    }
    else
    {
      v17 = this[17];
      v18 = sub_62045010(this + 15);
      sub_620452F0(v17, 1 - v18, v53);
    }
  }
  memset(this + 6, 0, 0x24u);
  this[6] = 36;
  this[8] = v50;
  v10 = a7 == 0;
  this[10] = (char *)this + 130;
  this[7] = 98688;
  if ( !v10 )
    this[7] = 229808;
  this[7] |= 8u;
  if ( (*(int (__stdcall **)(int, _DWORD *, int *, _DWORD))(*(_DWORD *)a2 + 12))(a2, this + 6, &v52, 0) )
  {
    v54 = -1;
    std::string::_Tidy(1);
    return 1359610369;
  }
  (**(void (__stdcall ***)(int, int *, int))v52)(v52, dword_62053EC4, (int)(this + 4));
  (*(void (__stdcall **)(int))(*(_DWORD *)v52 + 8))(v52);
  v23 = v15[1];
  if ( v23 )
  {
    a7 = (v15[2] - v23) >> 3;
    v24 = a7;
  }
  else
  {
    v24 = 0;
    a7 = 0;
  }
  v25 = v15[1];
  if ( v25 )
    v26 = (v15[2] - v25) >> 3;
  else
    v26 = 0;
  v27 = v50 / v26;
  v51 = v50 / v26;
  if ( v24 == 1 )
  {
    v28 = this[16];
    *(_DWORD *)(v28 + 4) = CreateEventA(0, 0, 0, 0);
    v29 = (_DWORD *)this[16];
    if ( !v29[1] )
    {
LABEL_28:
      v54 = -1;
      std::string::_Tidy(1);
      return 1896481282;
    }
    *v29 = -1;
  }
  else
  {
    v30 = 0;
    if ( v24 > 0 )
    {
      v55 = v27;
      do
      {
        v31 = this[16];
        *(_DWORD *)(v31 + 8 * v30 + 4) = CreateEventA(0, 0, 0, 0);
        v32 = this[16];
        if ( !*(_DWORD *)(v32 + 8 * v30 + 4) )
          goto LABEL_28;
        *(_DWORD *)(v32 + 8 * v30++) = v55 - *(unsigned __int16 *)(this[10] + 12);
        v55 += v51;
      }
      while ( v30 < a7 );
    }
  }
  if ( (**(int (__stdcall ***)(_DWORD, int *, int))this[4])(this[4], dword_62053E54, (int)(this + 5)) )
  {
    v54 = -1;
    std::string::_Tidy(1);
    return 1359610371;
  }
  v33 = v15[1];
  if ( v33 )
    v34 = (v15[2] - v33) >> 3;
  else
    v34 = 0;
  if ( (*(int (__stdcall **)(_DWORD, int, _DWORD))(*(_DWORD *)this[5] + 12))(this[5], v34, this[16]) )
  {
    if ( pszFileName )
    {
      v35 = *(pszFileName - 1);
      if ( v35 && v35 != -1 )
      {
        *(pszFileName - 1) = v35 - 1;
        return 1359610372;
      }
      sub_62046130(pszFileName - 1);
    }
    return 1359610372;
  }
  else
  {
    (*(void (__stdcall **)(_DWORD, _DWORD))(*(_DWORD *)this[4] + 60))(this[4], 0);
    v36 = a5;
    v37 = *this | 1;
    this[2] = 0;
    *this = v37;
    v38 = (char *)(this + 73);
    v39 = -1;
    v40 = v36;
    if ( v38 == &a3 )
    {
      if ( *((_DWORD *)v38 + 2) < v36 )
        std::_Xran();
      std::string::_Split(v38);
      v41 = *((_DWORD *)v38 + 2) - v40;
      if ( v41 != -1 )
        v39 = *((_DWORD *)v38 + 2) - v40;
      if ( v39 )
      {
        memcpy((void *)(*((_DWORD *)v38 + 1) + v40), (const void *)(*((_DWORD *)v38 + 1) + v40 + v39), v41 - v39);
        v42 = *((_DWORD *)v38 + 2) - v39;
        if ( (unsigned __int8)sub_620456F0(v42, 0) )
          std::string::_Eos(v42);
      }
      sub_620455B0(0, 0);
    }
    else
    {
      if ( !v36 )
        goto LABEL_74;
      v43 = (int *)pszFileName;
      if ( !pszFileName )
        v43 = &dword_62053214;
      if ( *((_BYTE *)v43 - 1) < 0xFEu )
      {
        std::string::_Tidy(1);
        v44 = (int *)pszFileName;
        if ( !pszFileName )
          v44 = &dword_62053214;
        v45 = a5;
        v46 = a6;
        *((_DWORD *)v38 + 1) = v44;
        *((_DWORD *)v38 + 2) = v45;
        *((_DWORD *)v38 + 3) = v46;
        ++*((_BYTE *)v44 - 1);
      }
      else
      {
LABEL_74:
        if ( (unsigned __int8)sub_620456F0(v40, 1) )
        {
          v47 = (int *)pszFileName;
          if ( !pszFileName )
            v47 = &dword_62053214;
          qmemcpy(*((void **)v38 + 1), v47, v40);
          v48 = *((_DWORD *)v38 + 1);
          *((_DWORD *)v38 + 2) = v40;
          *(_BYTE *)(v40 + v48) = 0;
        }
      }
    }
    if ( pszFileName )
    {
      v49 = *(pszFileName - 1);
      if ( !v49 || v49 == -1 )
        sub_62046130(pszFileName - 1);
      else
        *(pszFileName - 1) = v49 - 1;
    }
    return 0;
  }
}

/* ===== sub_62041E70 ===== */
/* 62041E70..62041FA7  311 B */
char *__thiscall sub_62041E70(_WORD *this)
{
  char *v2; // eax
  char *v3; // edi
  int v4; // eax
  int v5; // eax
  int v6; // eax
  bool v7; // bl
  void *v8; // esi
  char v10; // [esp-14h] [ebp-34h] BYREF
  LPSTR v11; // [esp-10h] [ebp-30h]
  int v12; // [esp-Ch] [ebp-2Ch]
  int v13; // [esp-8h] [ebp-28h]
  BOOL v14; // [esp-4h] [ebp-24h]
  char v15; // [esp+0h] [ebp-20h]
  char v16; // [esp+Fh] [ebp-11h] BYREF
  char *v17; // [esp+10h] [ebp-10h]
  int v18; // [esp+1Ch] [ebp-4h]

  v2 = (char *)sub_620460E0(0x134u);
  v17 = v2;
  v18 = 0;
  if ( v2 )
    v3 = (char *)sub_620417F0(v2);
  else
    v3 = 0;
  v18 = -1;
  if ( v3 )
  {
    if ( (*(_BYTE *)this & 1) == 0 )
      return v3;
    v14 = this[57] != this[66];
    v17 = &v10;
    sub_62044DC0(this + 146);
    v18 = 1;
    v4 = sub_62045CB0(&v16);
    LOBYTE(v18) = 3;
    v5 = sub_62045290(v4);
    v6 = sub_62041FB0(v5);
    v7 = sub_620419E0(v3, v6, v10, v11, v12, v13, v14) == 0;
    v18 = -1;
    if ( !InterlockedDecrement(&Addend) )
    {
      InterlockedDecrement(&Addend);
      v8 = ArgList;
      if ( ArgList )
      {
        sub_62043110(v15);
        sub_62046130(v8);
      }
      ArgList = 0;
    }
    if ( v7 )
      return v3;
    sub_620418A0(v3);
    sub_62046130(v3);
  }
  return 0;
}

/* ===== sub_62041FB0 ===== */
/* 62041FB0..62041FB4  4 B */
int __thiscall sub_62041FB0(_DWORD *this)
{
  return this[2];
}

/* ===== sub_62041FC0 ===== */
/* 62041FC0..62042254  660 B */
int __thiscall sub_62041FC0(unsigned int *this)
{
  unsigned int v2; // eax
  unsigned int v3; // eax
  unsigned int v4; // ecx
  unsigned int v5; // ebx
  int v6; // eax
  int v8; // eax
  int v9; // edi
  char v10; // dl
  int v11; // eax
  DWORD v12; // ecx
  unsigned int v13; // edi
  int v14; // edx
  int *v15; // ecx
  int v16; // ebx
  int v17; // eax
  DWORD v18; // ecx
  int v19; // edi
  char v20; // dl
  int v21; // eax
  DWORD v22; // ecx
  unsigned int v23; // eax
  bool v24; // zf
  unsigned int v25; // eax
  int v26; // [esp+30h] [ebp-14h] BYREF
  DWORD pdwOutputBytes; // [esp+34h] [ebp-10h] BYREF
  int v28; // [esp+38h] [ebp-Ch] BYREF
  int v29; // [esp+3Ch] [ebp-8h] BYREF
  _BYTE v30[4]; // [esp+40h] [ebp-4h] BYREF

  v2 = *this;
  if ( (*this & 1) == 0 )
    return -234881028;
  if ( (v2 & 0x200) != 0 )
  {
    if ( (v2 & 0x400) == 0 )
    {
      v13 = this[8];
      v14 = this[2] % v13;
      v15 = (int *)this[4];
      v16 = *v15;
      v17 = (*(int (__stdcall **)(int *, int, unsigned int, int *, DWORD *, int *, _BYTE *, _DWORD))(*v15 + 44))(
              v15,
              v14,
              v13,
              &v26,
              &pdwOutputBytes,
              &v28,
              v30,
              0);
      if ( v17 )
      {
        if ( v17 == -2005401450 )
          sub_620423E0(0);
        return 1359610625;
      }
      if ( sub_620415E0((int)(this + 19), (char *)v26, pdwOutputBytes, (unsigned int *)&v29) < 0 )
      {
        (*(void (__stdcall **)(unsigned int, int, _DWORD, int, _DWORD))(*(_DWORD *)this[4] + 76))(
          this[4],
          v26,
          0,
          v28,
          0);
        return 1359610628;
      }
      v18 = pdwOutputBytes;
      if ( v29 != pdwOutputBytes )
      {
        v19 = v29 + v26;
        v20 = pdwOutputBytes - v29;
        LOBYTE(v16) = *((_WORD *)this + 72) != 8 ? 0 : 0x80;
        BYTE1(v16) = v16;
        v21 = v16 << 16;
        LOWORD(v21) = v16;
        v22 = (pdwOutputBytes - v29) >> 2;
        memset32((void *)(v29 + v26), v21, v22);
        memset((void *)(v19 + 4 * v22), v16, v20 & 3);
        v18 = pdwOutputBytes;
      }
      (*(void (__stdcall **)(unsigned int, int, DWORD, int, _DWORD))(*(_DWORD *)this[4] + 76))(
        this[4],
        v26,
        v18,
        v28,
        0);
      v23 = *this;
      v24 = (*this & 0x40) == 0;
      this[2] += pdwOutputBytes;
      if ( v24 )
        *this = v23 & 0xFAFFFFFF | 0x4000000;
      v25 = *this;
      BYTE1(v25) = BYTE1(*this) | 4;
      *this = v25;
    }
    return 0;
  }
  else
  {
    v3 = this[16];
    if ( v3 )
      v4 = (int)(this[17] - v3) >> 3;
    else
      v4 = 0;
    v5 = this[8];
    v6 = (*(int (__stdcall **)(unsigned int, unsigned int, unsigned int, int *, DWORD *, int *, _BYTE *, _DWORD))(*(_DWORD *)this[4] + 44))(
           this[4],
           this[2] % v5,
           v5 / v4,
           &v26,
           &pdwOutputBytes,
           &v28,
           v30,
           0);
    if ( v6 )
    {
      if ( v6 == -2005401450 )
      {
        sub_620423E0(0);
        return 1359610625;
      }
      return 1359610625;
    }
    v8 = sub_620415E0((int)(this + 19), (char *)v26, pdwOutputBytes, (unsigned int *)&v29);
    if ( v8 >= 0 )
    {
      if ( v8 > 0 )
      {
        sub_620415B0((HMMIO *)this + 19);
        if ( (*(_BYTE *)this & 0x40) != 0 )
        {
          sub_620415E0((int)(this + 19), (char *)(v26 + v29), pdwOutputBytes - v29, (unsigned int *)&v29);
        }
        else
        {
          v9 = v29 + v26;
          v10 = pdwOutputBytes - v29;
          LOBYTE(v5) = *((_WORD *)this + 72) != 8 ? 0 : 0x80;
          BYTE1(v5) = v5;
          v11 = v5 << 16;
          LOWORD(v11) = v5;
          v12 = (pdwOutputBytes - v29) >> 2;
          memset32((void *)(v29 + v26), v11, v12);
          memset((void *)(v9 + 4 * v12), v5, v10 & 3);
          *this = *this & 0xFCFFFFFF | 0x2000000;
        }
      }
      (*(void (__stdcall **)(unsigned int, int, DWORD, int, _DWORD))(*(_DWORD *)this[4] + 76))(
        this[4],
        v26,
        pdwOutputBytes,
        v28,
        0);
      this[2] += pdwOutputBytes;
      return 0;
    }
    else
    {
      (*(void (__stdcall **)(unsigned int, int, _DWORD, int, _DWORD))(*(_DWORD *)this[4] + 76))(this[4], v26, 0, v28, 0);
      return 1359610626;
    }
  }
}

/* ===== sub_62042260 ===== */
/* 62042260..620423DE  382 B */
int __usercall sub_62042260@<eax>(int a1@<ecx>, int a2@<ebx>)
{
  int v3; // eax
  unsigned int v4; // ecx
  unsigned int v5; // ebx
  int v6; // eax
  char *v8; // edi
  char v9; // dl
  int v10; // eax
  unsigned int v11; // ecx
  char *v12; // edi
  char v13; // dl
  int v14; // eax
  unsigned int v15; // ecx
  unsigned int v16; // [esp+34h] [ebp-10h] BYREF
  char *v17; // [esp+38h] [ebp-Ch] BYREF
  int v18; // [esp+3Ch] [ebp-8h] BYREF
  char v19[4]; // [esp+40h] [ebp-4h] BYREF

  if ( (*(_DWORD *)a1 & 1) == 0 )
    return -234881028;
  if ( (*(_DWORD *)a1 & 0x200) != 0 )
  {
    if ( (*(int (__stdcall **)(_DWORD, _DWORD, _DWORD, char **, unsigned int *, int *, char *, int))(**(_DWORD **)(a1 + 16) + 44))(
           *(_DWORD *)(a1 + 16),
           0,
           *(_DWORD *)(a1 + 32),
           &v17,
           &v16,
           &v18,
           v19,
           2) )
    {
      return 1359610883;
    }
    else
    {
      v12 = v17;
      v13 = v16;
      LOBYTE(a2) = *(_WORD *)(a1 + 144) != 8 ? 0 : 0x80;
      BYTE1(a2) = a2;
      v14 = a2 << 16;
      LOWORD(v14) = a2;
      v15 = v16 >> 2;
      memset32(v17, v14, v16 >> 2);
      memset(&v12[4 * v15], a2, v13 & 3);
      (*(void (__stdcall **)(_DWORD, char *, unsigned int, int, _DWORD))(**(_DWORD **)(a1 + 16) + 76))(
        *(_DWORD *)(a1 + 16),
        v17,
        v16,
        v18,
        0);
      return 0;
    }
  }
  else
  {
    v3 = *(_DWORD *)(a1 + 64);
    if ( v3 )
      v4 = (*(_DWORD *)(a1 + 68) - v3) >> 3;
    else
      v4 = 0;
    v5 = *(_DWORD *)(a1 + 32);
    v6 = (*(int (__stdcall **)(_DWORD, unsigned int, unsigned int, char **, unsigned int *, int *, char *, _DWORD))(**(_DWORD **)(a1 + 16) + 44))(
           *(_DWORD *)(a1 + 16),
           *(_DWORD *)(a1 + 8) % v5,
           v5 / v4,
           &v17,
           &v16,
           &v18,
           v19,
           0);
    if ( v6 )
    {
      if ( v6 == -2005401450 )
        sub_620423E0(0);
      return 1359610881;
    }
    else
    {
      v8 = v17;
      v9 = v16;
      LOBYTE(v5) = *(_WORD *)(a1 + 144) != 8 ? 0 : 0x80;
      BYTE1(v5) = v5;
      v10 = v5 << 16;
      LOWORD(v10) = v5;
      v11 = v16 >> 2;
      memset32(v17, v10, v16 >> 2);
      memset(&v8[4 * v11], v5, v9 & 3);
      (*(void (__stdcall **)(_DWORD, char *, unsigned int, int, _DWORD))(**(_DWORD **)(a1 + 16) + 76))(
        *(_DWORD *)(a1 + 16),
        v17,
        v16,
        v18,
        0);
      *(_DWORD *)(a1 + 8) += v16;
      return 0;
    }
  }
}

/* ===== sub_620423E0 ===== */
/* 620423E0..620425C0  480 B */
int __thiscall sub_620423E0(unsigned int *this, int a2)
{
  unsigned int v3; // eax
  _DWORD *v4; // ebp
  int v5; // eax
  void *v6; // eax
  int v7; // ecx
  bool v8; // bl
  void *v9; // edi
  unsigned int v11; // eax
  unsigned int v12; // eax
  int v13; // edi
  int v14; // eax
  int v15; // ecx
  int v16; // edx
  int v17; // ebx
  _DWORD *v18; // ebx
  int *v19; // [esp-10h] [ebp-34h]
  int v20; // [esp+14h] [ebp-10h] BYREF
  int v21; // [esp+20h] [ebp-4h]

  v3 = this[4];
  v4 = this + 4;
  *this &= ~1u;
  if ( !(*(int (__stdcall **)(unsigned int))(*(_DWORD *)v3 + 80))(v3) )
    goto LABEL_29;
  (*(void (__stdcall **)(_DWORD))(*(_DWORD *)*v4 + 8))(*v4);
  if ( !InterlockedIncrement(&Addend) )
  {
    InterlockedIncrement(&Addend);
    v5 = sub_620460E0(0x60u);
    v21 = 0;
    if ( v5 )
      v6 = (void *)sub_62042F90(v5);
    else
      v6 = 0;
    ArgList = v6;
  }
  v19 = (int *)*((_DWORD *)ArgList + 2);
  v7 = *v19;
  v21 = 1;
  v8 = (*(int (__stdcall **)(int *, unsigned int *, int *, _DWORD))(v7 + 12))(v19, this + 6, &v20, 0) != 0;
  v21 = -1;
  if ( !InterlockedDecrement(&Addend) )
  {
    InterlockedDecrement(&Addend);
    v9 = ArgList;
    if ( ArgList )
    {
      sub_62043110();
      sub_62046130(v9);
    }
    ArgList = 0;
  }
  if ( v8 )
    return 1359611137;
  (**(void (__stdcall ***)(_DWORD, int *, _DWORD *))*v4)(*v4, dword_62053EC4, v4);
  v11 = this[5];
  if ( v11 )
  {
    (*(void (__stdcall **)(unsigned int))(*(_DWORD *)v11 + 8))(this[5]);
    this[5] = 0;
  }
  v12 = this[16];
  if ( v12 )
    v13 = (int)(this[17] - v12) >> 3;
  else
    v13 = 0;
  v14 = this[8] / v13;
  if ( v13 == 1 )
  {
    *(_DWORD *)this[16] = -1;
  }
  else
  {
    v15 = 0;
    if ( v13 > 0 )
    {
      v16 = this[8] / v13;
      do
      {
        v17 = v16 - *(unsigned __int16 *)(this[10] + 12);
        v16 += v14;
        *(_DWORD *)(this[16] + 8 * v15++) = v17;
      }
      while ( v15 < v13 );
    }
  }
  v18 = this + 5;
  if ( (**(int (__stdcall ***)(unsigned int, int *, int))this[4])(this[4], dword_62053E54, (int)(this + 5)) )
    return 1359611138;
  if ( (*(int (__stdcall **)(_DWORD, int, unsigned int))(*(_DWORD *)*v18 + 12))(*v18, v13, this[16]) )
  {
    if ( *v18 )
    {
      (*(void (__stdcall **)(_DWORD))(*(_DWORD *)*v18 + 8))(*v18);
      *v18 = 0;
    }
    return 1359611140;
  }
  else
  {
LABEL_29:
    *this |= 1u;
    if ( a2 )
      return sub_62041FC0(this);
    else
      return 0;
  }
}

/* ===== sub_620425C0 ===== */
/* 620425C0..62042868  680 B */
int __thiscall sub_620425C0(int this, char a2, unsigned int a3)
{
  unsigned int v4; // eax
  int result; // eax
  unsigned int v6; // eax
  BOOL v7; // eax
  unsigned int v8; // eax
  int v9; // ecx
  char v10; // al
  unsigned int v11; // ecx
  unsigned int v12; // eax
  int v13; // ecx
  int v14; // eax
  void *v15; // eax
  int v16; // eax
  int v17; // eax
  int v18; // edi
  int v19; // ebp
  void *v20; // edi
  int v21; // [esp-4h] [ebp-30h]
  _BYTE v22[4]; // [esp+14h] [ebp-18h] BYREF
  __int64 v23; // [esp+18h] [ebp-14h]
  int v24; // [esp+28h] [ebp-4h]

  v4 = *(_DWORD *)this;
  if ( (*(_DWORD *)this & 1) == 0 )
    return -251001343;
  if ( (a2 & 1) != 0 )
    LOBYTE(v4) = v4 | 0x40;
  else
    LOBYTE(v4) = v4 & 0xBF;
  *(_DWORD *)this = v4;
  if ( (*(int (__stdcall **)(_DWORD, _BYTE *))(**(_DWORD **)(this + 16) + 36))(*(_DWORD *)(this + 16), v22) )
    return 1359611394;
  if ( (v22[0] & 2) == 0 || (result = sub_620423E0((unsigned int *)this, 0)) == 0 )
  {
    v6 = *(_DWORD *)this;
    if ( (*(_DWORD *)this & 4) != 0 )
    {
      LOBYTE(v6) = v6 & 0xFB;
      *(_DWORD *)this = v6;
LABEL_12:
      v7 = (*(_DWORD *)this & 0x200) == 0 || (*(_DWORD *)this & 0x40) != 0;
      return (*(int (__stdcall **)(_DWORD, _DWORD, _DWORD, BOOL))(**(_DWORD **)(this + 16) + 48))(
               *(_DWORD *)(this + 16),
               0,
               0,
               v7) != 0
           ? 0x510A0603
           : 0;
    }
    if ( (v6 & 0x7F000000) != 0 )
      return 0;
    *(_DWORD *)(this + 8) = 0;
    sub_620415B0((HMMIO *)(this + 76));
    (*(void (__stdcall **)(_DWORD, _DWORD))(**(_DWORD **)(this + 16) + 52))(*(_DWORD *)(this + 16), 0);
    v8 = *(_DWORD *)this;
    if ( (*(_DWORD *)this & 0x400) != 0 )
    {
      *(_DWORD *)this = v8 | 0x4000000;
      goto LABEL_19;
    }
    *(_DWORD *)this = v8 | 0x1000000;
    v16 = *(_DWORD *)(this + 64);
    if ( v16 && (unsigned int)((*(_DWORD *)(this + 68) - v16) >> 3) >= 2 )
    {
      v18 = 2;
    }
    else
    {
      v17 = *(_DWORD *)(this + 64);
      if ( v17 )
        v18 = (*(_DWORD *)(this + 68) - v17) >> 3;
      else
        v18 = 0;
    }
    v19 = 0;
    if ( v18 <= 0 )
    {
LABEL_19:
      v9 = -4700;
      if ( (*(_BYTE *)this & 0x10) == 0 )
        v9 = *(_DWORD *)(this + 4);
      (*(void (__stdcall **)(_DWORD, int))(**(_DWORD **)(this + 16) + 60))(*(_DWORD *)(this + 16), v9);
      v10 = a2;
      if ( (a2 & 0x10) != 0 )
      {
        v11 = *(_DWORD *)this;
        BYTE1(v11) = BYTE1(*(_DWORD *)this) | 1;
        *(_DWORD *)this = v11;
      }
      if ( (a2 & 4) != 0 )
      {
        v12 = *(_DWORD *)this;
        LOBYTE(v12) = *(_DWORD *)this & 0xCF | 0x10;
        v13 = *(_DWORD *)(this + 4) + 4700;
        *(_DWORD *)this = v12;
        *(_DWORD *)(this + 272) = -4700;
        *(_DWORD *)(this + 276) = v13;
        if ( !InterlockedIncrement(&Addend) )
        {
          InterlockedIncrement(&Addend);
          v14 = sub_620460E0(0x60u);
          LODWORD(v23) = v14;
          v24 = 0;
          if ( v14 )
            v15 = (void *)sub_62042F90(v14);
          else
            v15 = 0;
          ArgList = v15;
        }
        v24 = 1;
        *(float *)(this + 280) = ((double (__thiscall *)(_DWORD))*(_DWORD *)(**((_DWORD **)ArgList + 20) + 12))(*((_DWORD *)ArgList + 20));
        v24 = -1;
        if ( !InterlockedDecrement(&Addend) )
        {
          InterlockedDecrement(&Addend);
          v20 = ArgList;
          if ( ArgList )
          {
            sub_62043110();
            sub_62046130(v20);
          }
          ArgList = 0;
        }
        LODWORD(v23) = a3;
        HIDWORD(v23) = 0;
        v21 = *(_DWORD *)(this + 16);
        *(float *)(this + 284) = (double)a3 * 0.001 + *(float *)(this + 280);
        *(float *)(this + 288) = 3.1415926535 * 500.0 / (double)v23;
        (*(void (__stdcall **)(int, int))(*(_DWORD *)v21 + 60))(v21, -4700);
        v10 = a2;
      }
      if ( (v10 & 2) != 0 )
        return 0;
      goto LABEL_12;
    }
    while ( 1 )
    {
      result = sub_62041FC0((unsigned int *)this);
      if ( result )
        break;
      if ( ++v19 >= v18 )
        goto LABEL_19;
    }
    *(_DWORD *)this &= ~0x1000000u;
  }
  return result;
}

/* ===== sub_62042870 ===== */
/* 62042870..6204288A  26 B */
BOOL __thiscall sub_62042870(int *this)
{
  int v1; // eax

  v1 = *this;
  return (*this & 1) != 0 && (v1 & 0x7F000000) != 0 && (v1 & 4) == 0;
}

/* ===== sub_62042890 ===== */
/* 62042890..620428B1  33 B */
int __thiscall sub_62042890(_DWORD **this)
{
  _DWORD *v3; // eax

  if ( (*(int (__stdcall **)(_DWORD *))(*this[4] + 72))(this[4]) )
    return 1359611649;
  v3 = *this;
  LOBYTE(v3) = (unsigned __int8)*this | 4;
  *this = v3;
  return 0;
}

/* ===== sub_620428C0 ===== */
/* 620428C0..62042902  66 B */
int __thiscall sub_620428C0(void *this)
{
  if ( (*(_BYTE *)this & 1) != 0 )
  {
    (*(void (__stdcall **)(_DWORD))(**((_DWORD **)this + 4) + 72))(*((_DWORD *)this + 4));
    *(_DWORD *)this &= 0x80FCFFFB;
    sub_620415B0((HMMIO *)this + 19);
    (*(void (__stdcall **)(_DWORD, _DWORD))(**((_DWORD **)this + 4) + 52))(*((_DWORD *)this + 4), 0);
  }
  if ( (*(_DWORD *)this & 0x100) != 0 )
    return sub_62042910(this);
  else
    return 0;
}

/* ===== sub_62042910 ===== */
/* 62042910..620429AB  155 B */
int __thiscall sub_62042910(unsigned int *this)
{
  int v2; // edi
  unsigned int v3; // eax
  unsigned int v4; // eax
  unsigned int v5; // eax
  unsigned int v6; // eax
  int v7; // ebx
  unsigned int v8; // edx
  unsigned int v9; // ecx

  v2 = 0;
  v3 = this[4];
  if ( v3 )
  {
    (*(void (__stdcall **)(unsigned int))(*(_DWORD *)v3 + 72))(v3);
    v4 = this[4];
    if ( v4 )
    {
      (*(void (__stdcall **)(unsigned int))(*(_DWORD *)v4 + 8))(this[4]);
      this[4] = 0;
    }
  }
  v5 = this[5];
  if ( v5 )
  {
    (*(void (__stdcall **)(unsigned int))(*(_DWORD *)v5 + 8))(this[5]);
    this[5] = 0;
  }
  v6 = this[16];
  if ( v6 )
    v7 = (int)(this[17] - v6) >> 3;
  else
    v7 = 0;
  if ( v7 > 0 )
  {
    do
    {
      v8 = this[16];
      if ( *(_DWORD *)(v8 + 8 * v2 + 4) )
      {
        CloseHandle(*(HANDLE *)(v8 + 8 * v2 + 4));
        *(_DWORD *)(this[16] + 8 * v2 + 4) = 0;
      }
      ++v2;
    }
    while ( v2 < v7 );
  }
  sub_62041530((int)(this + 19));
  v9 = *this;
  *this = 0;
  if ( ((v9 >> 8) & 1) != 0 )
    *this = 0x100000;
  return 0;
}

/* ===== sub_620429B0 ===== */
/* 620429B0..620429CF  31 B */
_DWORD *__thiscall sub_620429B0(_DWORD *this)
{
  int v1; // ecx
  _DWORD *result; // eax
  _DWORD *v3; // [esp+8h] [ebp-4h] BYREF

  v3 = this;
  v1 = this[4];
  result = 0;
  v3 = 0;
  if ( v1 )
  {
    (*(void (__stdcall **)(int, _DWORD **))(*(_DWORD *)v1 + 24))(v1, &v3);
    return v3;
  }
  return result;
}

/* ===== sub_620429D0 ===== */
/* 620429D0..620429F9  41 B */
int __thiscall sub_620429D0(_DWORD *this, int a2)
{
  int v2; // eax

  v2 = this[4];
  if ( !v2 )
    return -234881030;
  this[1] = a2;
  return (*(int (__stdcall **)(int, int))(*(_DWORD *)v2 + 60))(v2, a2) != 0 ? 0x510A0801 : 0;
}

/* ===== sub_62042A00 ===== */
/* 62042A00..62042B75  373 B */
int __thiscall sub_62042A00(float *this, int a2, unsigned int a3)
{
  _DWORD *v4; // eax
  int v5; // ecx
  int v6; // eax
  void *v7; // eax
  void *v8; // edi
  int result; // eax

  if ( (*(_BYTE *)this & 1) == 0 )
    return -234881030;
  v4 = sub_620429B0(this);
  v5 = *(_DWORD *)this;
  if ( (int)v4 >= a2 )
  {
    *((_DWORD *)this + 68) = a2;
    *(_DWORD *)this = v5 & 0xFFFFFFCF | 0x20;
    *((_DWORD *)this + 69) = (char *)v4 - a2;
  }
  else
  {
    *(_DWORD *)this = v5 & 0xFFFFFFCF | 0x10;
    *((_DWORD *)this + 68) = v4;
    *((_DWORD *)this + 69) = a2 - (_DWORD)v4;
  }
  if ( !InterlockedIncrement(&Addend) )
  {
    InterlockedIncrement(&Addend);
    v6 = sub_620460E0(0x60u);
    if ( v6 )
      v7 = (void *)sub_62042F90(v6);
    else
      v7 = 0;
    ArgList = v7;
  }
  this[70] = ((double (__thiscall *)(_DWORD))*(_DWORD *)(**((_DWORD **)ArgList + 20) + 12))(*((_DWORD *)ArgList + 20));
  if ( !InterlockedDecrement(&Addend) )
  {
    InterlockedDecrement(&Addend);
    v8 = ArgList;
    if ( ArgList )
    {
      sub_62043110();
      sub_62046130(v8);
    }
    ArgList = 0;
  }
  result = 0;
  this[71] = (double)a3 * 0.001 + this[70];
  *((_DWORD *)this + 1) = a2;
  this[72] = 3.1415926535 * 500.0 / (double)a3;
  return result;
}

/* ===== sub_62042B80 ===== */
/* 62042B80..62042BCD  77 B */
int __thiscall sub_62042B80(int (__stdcall ****this)(_DWORD, int *, _DWORD *), int a2)
{
  int (__stdcall ****v3)(_DWORD, int *, _DWORD *); // [esp+14h] [ebp-4h] BYREF
  void *retaddr; // [esp+18h] [ebp+0h]

  v3 = this;
  if ( (*(_BYTE *)this & 1) == 0 )
    return -234881030;
  if ( (**this[4])(this[4], dword_62053E94, &v3) < 0 )
    return -234881029;
  ((void (__stdcall *)(int (__stdcall ****)(_DWORD, int *, _DWORD *), int, int (__stdcall ****)(_DWORD, int *, _DWORD *)))(*v3)[3])(
    v3,
    a2,
    v3);
  (*(void (__cdecl **)(void *))(*(_DWORD *)retaddr + 8))(retaddr);
  return 0;
}

/* ===== sub_62042BD0 ===== */
/* 62042BD0..62042C22  82 B */
int __thiscall sub_62042BD0(int (__stdcall ****this)(_DWORD, int *, _DWORD *), int a2, int a3)
{
  int (__stdcall ****v4)(_DWORD, int *, _DWORD *); // [esp+18h] [ebp-4h] BYREF
  void *retaddr; // [esp+1Ch] [ebp+0h]

  v4 = this;
  if ( (*(_BYTE *)this & 1) == 0 )
    return -234881030;
  if ( (**this[4])(this[4], dword_62053E94, &v4) < 0 )
    return -234881029;
  ((void (__stdcall *)(int (__stdcall ****)(_DWORD, int *, _DWORD *), int, int, int (__stdcall ****)(_DWORD, int *, _DWORD *)))(*v4)[12])(
    v4,
    a2,
    a3,
    v4);
  (*(void (__cdecl **)(void *))(*(_DWORD *)retaddr + 8))(retaddr);
  return 0;
}

/* ===== sub_62042C30 ===== */
/* 62042C30..62042C54  36 B */
int __thiscall sub_62042C30(_DWORD **this, int a2)
{
  if ( (*(_BYTE *)this & 1) != 0 && (*(int (__stdcall **)(_DWORD *, int))(*this[4] + 32))(this[4], a2) >= 0 )
    return 0;
  else
    return -234881030;
}

/* ===== sub_62042C60 ===== */
/* 62042C60..62042C84  36 B */
int __thiscall sub_62042C60(_DWORD **this, int a2)
{
  if ( (*(_BYTE *)this & 1) != 0 && (*(int (__stdcall **)(_DWORD *, int))(*this[4] + 68))(this[4], a2) >= 0 )
    return 0;
  else
    return -234881030;
}

/* ===== sub_62042C90 ===== */
/* 62042C90..62042CBB  43 B */
int __thiscall sub_62042C90(_DWORD *this, float a2)
{
  int v3; // edi

  v3 = sub_62042D70();
  if ( (*this & 0x30) != 0 && (*this & 0x7F000000) != 0 )
    sub_62042CC0(a2);
  return v3;
}

/* ===== sub_62042CC0 ===== */
/* 62042CC0..62042D6C  172 B */
int __thiscall sub_62042CC0(float *this, float a2)
{
  int v3; // edi
  double v4; // st7
  int v5; // eax
  int v6; // eax
  float v8; // eax

  v3 = 0;
  if ( this[71] > (double)a2 )
  {
    v4 = sin((a2 - this[70]) * this[72]);
  }
  else
  {
    v4 = 1.0;
    v3 = 1;
  }
  if ( (*(_DWORD *)this & 0x20) != 0 )
    v4 = 1.0 - v4;
  v5 = *((_DWORD *)this + 68) + (__int64)((double)*((int *)this + 69) * v4);
  if ( v5 > -4700 )
  {
    (*(void (__stdcall **)(_DWORD, int))(**((_DWORD **)this + 4) + 60))(*((_DWORD *)this + 4), v5);
    if ( v3 )
    {
      v8 = *this;
      LOBYTE(v8) = *(_DWORD *)this & 0xCF;
      *this = v8;
    }
  }
  else
  {
    v6 = *((_DWORD *)this + 4);
    *(_DWORD *)this &= ~0x20u;
    (*(void (__stdcall **)(int, int))(*(_DWORD *)v6 + 60))(v6, -10000);
    if ( (*(_DWORD *)this & 0x10000) != 0 )
    {
      *(_DWORD *)this = *(_DWORD *)this & 0x80FCFFFF | 0x4000000;
      return 0;
    }
  }
  return 0;
}

/* ===== sub_62042D70 ===== */
/* 62042D70..62042F88  536 B */
int __usercall sub_62042D70@<eax>(int a1@<ecx>, int a2@<ebx>)
{
  unsigned int v3; // eax
  int v5; // eax
  signed int v6; // ecx
  signed int v7; // eax
  int v8; // edi
  HANDLE *v9; // edx
  void *v10; // ebp
  DWORD v11; // eax
  int v12; // ecx
  void *v13; // eax
  void *v14; // eax
  void *v15; // edi
  HANDLE Handles[2]; // [esp+8h] [ebp-14h] BYREF
  int v17; // [esp+18h] [ebp-4h]

  v3 = *(_DWORD *)a1;
  if ( (*(_DWORD *)a1 & 0x200) != 0 && (v3 & 0x7F000000) != 0 )
  {
    Handles[0] = 0;
    if ( (v3 & 0x40) != 0 )
    {
      if ( WaitForSingleObject(*(HANDLE *)(*(_DWORD *)(a1 + 64) + 4), 0) == 258 )
        return 0;
    }
    else
    {
      (*(void (__stdcall **)(_DWORD, HANDLE *))(**(_DWORD **)(a1 + 16) + 36))(*(_DWORD *)(a1 + 16), Handles);
      if ( ((int)Handles[0] & 1) != 0 )
        return 0;
    }
  }
  else
  {
    v5 = *(_DWORD *)(a1 + 64);
    if ( v5 )
      v6 = (*(_DWORD *)(a1 + 68) - v5) >> 3;
    else
      v6 = 0;
    v7 = 0;
    if ( v6 > 0 )
    {
      v8 = *(_DWORD *)(a1 + 64);
      v9 = Handles;
      do
      {
        v10 = *(void **)(v8 + 8 * v7++ + 4);
        *v9++ = v10;
      }
      while ( v7 < v6 );
    }
    v11 = WaitForMultipleObjects(v6, Handles, 0, 0);
    if ( v11 == 258 )
      return 0;
    if ( v11 == -1 )
      return -234881025;
  }
  v12 = *(_DWORD *)a1 & 0x7F000000;
  switch ( v12 )
  {
    case 0x1000000:
      return sub_62041FC0((unsigned int *)a1);
    case 0x2000000:
      *(_DWORD *)a1 = *(_DWORD *)a1 & 0xF9FFFFFF | 0x4000000;
      return sub_62042260(a1, a2);
    case 0x4000000:
      if ( !InterlockedIncrement(&Addend) )
      {
        InterlockedIncrement(&Addend);
        v13 = (void *)sub_620460E0(0x60u);
        Handles[0] = v13;
        v17 = 0;
        if ( v13 )
          v14 = (void *)sub_62042F90(v13);
        else
          v14 = 0;
        v17 = -1;
        ArgList = v14;
      }
      PostMessageA(*((HWND *)ArgList + 1), 0x4853u, *(_DWORD *)(a1 + 12), 0);
      if ( !InterlockedDecrement(&Addend) )
      {
        InterlockedDecrement(&Addend);
        v15 = ArgList;
        if ( ArgList )
        {
          sub_62043110();
          sub_62046130(v15);
        }
        ArgList = 0;
      }
      return sub_620428C0((void *)a1);
    default:
      return 0;
  }
}

/* ===== sub_62042F90 ===== */
/* 62042F90..620430DA  330 B */
char *__thiscall sub_62042F90(char *this)
{
  int v2; // eax
  int v3; // eax
  _DWORD *v4; // edx
  _DWORD *v5; // edi
  _DWORD *v6; // eax
  _DWORD *i; // ecx
  int v8; // ecx
  char *result; // eax
  int v10; // eax
  _DWORD *v11; // ecx
  char v12; // [esp+Fh] [ebp-11h]

  *(_DWORD *)this = 0;
  *((_DWORD *)this + 1) = 0;
  *((_DWORD *)this + 2) = 0;
  *((_DWORD *)this + 3) = 0;
  *((_DWORD *)this + 4) = 0;
  *((_DWORD *)this + 5) = 0;
  *((_DWORD *)this + 7) = 0;
  *((_DWORD *)this + 8) = 16;
  *((_DWORD *)this + 15) = 0;
  this[64] = v12;
  *((_DWORD *)this + 17) = 0;
  *((_DWORD *)this + 18) = 0;
  *((_DWORD *)this + 19) = 0;
  CTimeCounter::CTimeCounter(this + 80, 0x7FFFFFFF);
  CMMTimer::CMMTimer((CMMTimer *)(this + 88));
  InitializeCriticalSection((LPCRITICAL_SECTION)(this + 36));
  InstallIPFProc();
  v2 = *((_DWORD *)this + 17);
  if ( v2 && (unsigned int)((*((_DWORD *)this + 19) - v2) >> 3) >= 0x20 )
    return this;
  v3 = sub_620460E0(0x100u);
  v4 = (_DWORD *)*((_DWORD *)this + 18);
  v5 = (_DWORD *)v3;
  v6 = (_DWORD *)*((_DWORD *)this + 17);
  for ( i = v5; v6 != v4; i += 2 )
  {
    if ( i )
    {
      *i = *v6;
      i[1] = v6[1];
    }
    v6 += 2;
  }
  sub_62046130(*((LPVOID *)this + 17));
  v8 = *((_DWORD *)this + 17);
  *((_DWORD *)this + 19) = v5 + 64;
  if ( v8 )
  {
    v10 = *((_DWORD *)this + 18);
    *((_DWORD *)this + 17) = v5;
    v11 = &v5[2 * ((v10 - v8) >> 3)];
    result = this;
    *((_DWORD *)this + 18) = v11;
  }
  else
  {
    *((_DWORD *)this + 17) = v5;
    result = this;
    *((_DWORD *)this + 18) = v5;
  }
  return result;
}

/* ===== sub_62043110 ===== */
/* 62043110..6204324C  316 B */
int __thiscall sub_62043110(char *this)
{
  void *v2; // eax
  void *v3; // eax
  int i; // edi
  void *v5; // ebp
  int result; // eax

  if ( (*this & 1) != 0 )
  {
    v2 = (void *)*((_DWORD *)this + 6);
    if ( v2 )
    {
      SetEvent(v2);
      v3 = (void *)*((_DWORD *)this + 5);
      if ( v3 )
      {
        WaitForSingleObject(v3, 0xBB8u);
        CloseHandle(*((HANDLE *)this + 5));
      }
      CloseHandle(*((HANDLE *)this + 6));
    }
    CMMTimer::DeleteTimerEvent((CMMTimer *)(this + 88), *((void **)this + 7));
    EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
    for ( i = *((_DWORD *)this + 17); i != *((_DWORD *)this + 18); i += 8 )
    {
      v5 = *(void **)(i + 4);
      if ( v5 )
      {
        sub_620418A0(*(char **)(i + 4));
        sub_62046130(v5);
      }
    }
    (*(void (__cdecl **)(_DWORD))(**((_DWORD **)this + 4) + 72))(*((_DWORD *)this + 4));
    (*(void (__cdecl **)(_DWORD))(**((_DWORD **)this + 4) + 8))(*((_DWORD *)this + 4));
    (*(void (__stdcall **)(_DWORD))(**((_DWORD **)this + 3) + 72))(*((_DWORD *)this + 3));
    (*(void (__stdcall **)(_DWORD))(**((_DWORD **)this + 3) + 8))(*((_DWORD *)this + 3));
    LeaveCriticalSection((LPCRITICAL_SECTION)(this + 36));
  }
  UnInstallIPFProc();
  DeleteCriticalSection((LPCRITICAL_SECTION)(this + 36));
  CMMTimer::~CMMTimer((CMMTimer *)(this + 88));
  CTimeCounter::~CTimeCounter((CTimeCounter *)(this + 80));
  sub_62046130(*((LPVOID *)this + 17));
  result = 0;
  *((_DWORD *)this + 17) = 0;
  *((_DWORD *)this + 18) = 0;
  *((_DWORD *)this + 19) = 0;
  return result;
}

/* ===== sub_62043260 ===== */
/* 62043260..62043334  212 B */
int __thiscall sub_62043260(_DWORD *this, unsigned int a2)
{
  unsigned int v3; // ebx
  unsigned int v4; // ecx
  int v5; // esi
  int v6; // esi
  unsigned int v7; // edx
  unsigned int v8; // edi
  int v9; // eax
  int v11; // [esp+10h] [ebp-18h] BYREF
  int v12; // [esp+14h] [ebp-14h] BYREF
  _DWORD v13[2]; // [esp+18h] [ebp-10h] BYREF
  int v14; // [esp+20h] [ebp-8h]
  int v15; // [esp+24h] [ebp-4h]

  v3 = a2;
  v4 = this[17];
  v5 = this[18] - v4;
  v13[0] = a2;
  v6 = v5 >> 3;
  v13[1] = 0;
  a2 = v4;
  if ( v6 <= 0 )
  {
LABEL_7:
    sub_62045E90(&a2, &a2);
    goto LABEL_8;
  }
  while ( 1 )
  {
    v7 = *(_DWORD *)(v4 + 8 * (v6 / 2));
    v8 = v4 + 8 * (v6 / 2);
    if ( v3 <= v7 )
      break;
    v4 = v8 + 8;
    a2 = v8 + 8;
    v6 += -1 - v6 / 2;
LABEL_6:
    if ( v6 <= 0 )
      goto LABEL_7;
  }
  if ( v3 < v7 )
  {
    v6 /= 2;
    goto LABEL_6;
  }
  v12 = sub_62045ED0(v4, v4 + 8 * (v6 / 2), v13);
  a2 += 8 * v6;
  v11 = sub_62045F20(v8 + 8, a2, v13);
  sub_62045E90(&v12, &v11);
LABEL_8:
  v9 = v14;
  if ( v14 == v15 )
    v9 = this[18];
  if ( v9 == this[18] )
    return 0;
  else
    return *(_DWORD *)(v9 + 4);
}

/* ===== sub_62043340 ===== */
/* 62043340..62043679  825 B */
int __thiscall sub_62043340(char *ArgList, int a2, int a3, void *a4)
{
  struct _RTL_CRITICAL_SECTION *v5; // edi
  char v6; // al
  _DWORD *v7; // ebp
  int v9; // eax
  int v10; // eax
  int v11; // eax
  _DWORD *v12; // ebp
  int v13; // edi
  char v14; // dl
  unsigned int v15; // ecx
  uintptr_t v16; // eax
  void *v17; // ecx
  int v18; // eax
  int v19; // ecx
  unsigned int v20; // edx
  int v21; // eax
  int v22; // ebx
  int v23; // edi
  int i; // ebp
  int v25; // ecx
  int v26; // eax
  unsigned int v27; // [esp+54h] [ebp-58h] BYREF
  unsigned int v28; // [esp+58h] [ebp-54h] BYREF
  void *v29; // [esp+5Ch] [ebp-50h] BYREF
  LPCRITICAL_SECTION lpCriticalSection; // [esp+60h] [ebp-4Ch]
  unsigned int ThrdAddr; // [esp+64h] [ebp-48h] BYREF
  _DWORD v32[2]; // [esp+68h] [ebp-44h] BYREF
  int v33; // [esp+70h] [ebp-3Ch]
  int v34; // [esp+74h] [ebp-38h]
  __int16 v35; // [esp+78h] [ebp-34h]
  _DWORD v36[12]; // [esp+7Ch] [ebp-30h] BYREF
  int v37; // [esp+B0h] [ebp+4h]

  v5 = (struct _RTL_CRITICAL_SECTION *)(ArgList + 36);
  lpCriticalSection = (LPCRITICAL_SECTION)(ArgList + 36);
  EnterCriticalSection((LPCRITICAL_SECTION)(ArgList + 36));
  v6 = *ArgList;
  v36[11] = 0;
  if ( (v6 & 1) != 0 )
  {
    LeaveCriticalSection(v5);
    return 0;
  }
  v7 = ArgList + 8;
  if ( DirectSoundCreate8(0, (LPDIRECTSOUND8 *)ArgList + 2, 0) < 0 )
  {
    LeaveCriticalSection(v5);
    return 1359613953;
  }
  if ( (*(int (__stdcall **)(_DWORD, int, int))(*(_DWORD *)*v7 + 24))(*v7, a2, 2) >= 0 )
  {
    memset(v36, 0, 0x24u);
    v9 = *v7;
    v36[0] = 36;
    v36[1] = 17;
    if ( (*(int (__stdcall **)(int, _DWORD *, char *, _DWORD))(*(_DWORD *)v9 + 12))(v9, v36, ArgList + 12, 0) >= 0 )
    {
      v32[0] = 65537;
      v32[1] = a3;
      v33 = 0;
      v10 = *((_DWORD *)ArgList + 3);
      v33 = 2 * a3;
      v35 = 0;
      v34 = 1048578;
      (*(void (__stdcall **)(int, _DWORD *))(*(_DWORD *)v10 + 56))(v10, v32);
      memset(v36, 0, 0x24u);
      v36[4] = v32;
      v11 = *v7;
      v12 = ArgList + 16;
      v36[0] = 36;
      v36[2] = 4;
      v36[1] = 8;
      if ( (*(int (__stdcall **)(int, _DWORD *, char *, _DWORD))(*(_DWORD *)v11 + 12))(v11, v36, ArgList + 16, 0) >= 0 )
      {
        if ( (*(int (__stdcall **)(_DWORD, _DWORD, _DWORD, void **, unsigned int *, int *, unsigned int *, int))(*(_DWORD *)*v12 + 44))(
               *v12,
               0,
               0,
               &v29,
               &v28,
               &a3,
               &v27,
               2) < 0 )
        {
          if ( *v12 )
          {
            (*(void (__stdcall **)(_DWORD))(*(_DWORD *)*v12 + 8))(*v12);
            *v12 = 0;
          }
        }
        else
        {
          memset(v29, 0, v28);
          v13 = a3;
          if ( a3 )
          {
            v14 = v27;
            v15 = v27 >> 2;
            memset((void *)a3, 0, 4 * (v27 >> 2));
            memset((void *)(v13 + 4 * v15), 0, v14 & 3);
            v13 = a3;
          }
          (*(void (__stdcall **)(_DWORD, void *, unsigned int, int, unsigned int))(*(_DWORD *)*v12 + 76))(
            *v12,
            v29,
            v28,
            v13,
            v27);
          (*(void (__stdcall **)(_DWORD, _DWORD, _DWORD, int))(*(_DWORD *)*v12 + 48))(*v12, 0, 0, 1);
        }
      }
      *((_DWORD *)ArgList + 6) = CreateEventA(0, 0, 0, 0);
      *((_DWORD *)ArgList + 7) = CMMTimer::SetTimerEvent((CMMTimer *)(ArgList + 88), 8u, 0);
      v16 = _beginthreadex(0, 0, StartAddress, ArgList, 0, &ThrdAddr);
      v17 = a4;
      *((_DWORD *)ArgList + 5) = v16;
      *((_DWORD *)ArgList + 1) = a2;
      v18 = 2 * (_DWORD)v17;
      *((_DWORD *)ArgList + 8) = 2 * (_DWORD)v17;
      v19 = *((_DWORD *)ArgList + 17);
      a3 = v18;
      if ( v19 )
        v20 = (*((_DWORD *)ArgList + 19) - v19) >> 3;
      else
        v20 = 0;
      if ( v20 < v18 )
      {
        if ( v18 < 0 )
          v18 = 0;
        v21 = sub_620460E0(8 * v18);
        v22 = *((_DWORD *)ArgList + 18);
        v23 = *((_DWORD *)ArgList + 17);
        v37 = v21;
        for ( i = v21; v23 != v22; i += 8 )
        {
          sub_62045D60(i, v23);
          v23 += 8;
        }
        a4 = (void *)*((_DWORD *)ArgList + 17);
        sub_62046130(a4);
        *((_DWORD *)ArgList + 19) = v37 + 8 * a3;
        v25 = *((_DWORD *)ArgList + 17);
        if ( v25 )
          v26 = (*((_DWORD *)ArgList + 18) - v25) >> 3;
        else
          v26 = 0;
        *((_DWORD *)ArgList + 17) = v37;
        *((_DWORD *)ArgList + 18) = v37 + 8 * v26;
      }
      *(_DWORD *)ArgList |= 1u;
      LeaveCriticalSection(lpCriticalSection);
      return 0;
    }
    if ( *v7 )
    {
      (*(void (__stdcall **)(_DWORD))(*(_DWORD *)*v7 + 8))(*v7);
      *v7 = 0;
    }
    LeaveCriticalSection(lpCriticalSection);
    return 1359613955;
  }
  else
  {
    if ( *v7 )
    {
      (*(void (__stdcall **)(_DWORD))(*(_DWORD *)*v7 + 8))(*v7);
      *v7 = 0;
    }
    LeaveCriticalSection(v5);
    return 1359613954;
  }
}

/* ===== StartAddress ===== */
/* 62043680..6204368C  12 B */
int __stdcall StartAddress(void *a1)
{
  return sub_62043690(a1);
}

/* ===== sub_62043690 ===== */
/* 62043690..620437EC  348 B */
int __thiscall sub_62043690(int this)
{
  void *EventHandle; // eax
  void *v3; // ecx
  DWORD v4; // eax
  DWORD v5; // eax
  struct _RTL_CRITICAL_SECTION *v6; // ebp
  int v7; // ecx
  double v8; // st7
  int i; // esi
  int *v10; // ebx
  int *v11; // esi
  int *v12; // ebp
  int *j; // esi
  int *v14; // edx
  int *v15; // ecx
  int *k; // eax
  int v17; // esi
  float v19; // [esp+10h] [ebp-1Ch]
  HANDLE Handles[2]; // [esp+18h] [ebp-14h] BYREF
  int v21; // [esp+28h] [ebp-4h]

  EventHandle = CMMTimer::GetEventHandle((CMMTimer *)(this + 88), *(void **)(this + 28));
  v3 = *(void **)(this + 24);
  Handles[0] = EventHandle;
  Handles[1] = v3;
  while ( 1 )
  {
    v4 = WaitForMultipleObjects(2u, Handles, 0, 0xBB8u);
    if ( !v4 )
      goto LABEL_5;
    v5 = v4 - 1;
    if ( !v5 )
      return 0;
    if ( v5 == 257 )
    {
LABEL_5:
      v6 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
      EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
      v7 = *(_DWORD *)(this + 80);
      v21 = 0;
      v8 = ((double (__thiscall *)(int))*(_DWORD *)(*(_DWORD *)v7 + 12))(v7);
      for ( i = *(_DWORD *)(this + 68); i != *(_DWORD *)(this + 72); i += 8 )
      {
        v19 = v8;
        sub_62042C90(*(_DWORD **)(i + 4), v19);
      }
      v10 = *(int **)(this + 72);
      v11 = *(int **)(this + 68);
      if ( v11 != v10 )
      {
        while ( (*(_DWORD *)v11[1] & 0x100000) == 0 )
        {
          v11 += 2;
          if ( v11 == v10 )
            goto LABEL_20;
        }
        if ( v11[1] )
          sub_620437F0(1);
        if ( v11 != v10 )
        {
          v12 = v11;
          for ( j = v11 + 2; j != v10; j += 2 )
          {
            if ( (*(_DWORD *)j[1] & 0x100000) != 0 )
            {
              sub_62045EB0(j[1]);
            }
            else
            {
              *v12 = *j;
              v12[1] = j[1];
              v12 += 2;
            }
          }
          v11 = v12;
          v6 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
        }
      }
LABEL_20:
      v14 = *(int **)(this + 72);
      v15 = v11;
      for ( k = v10; k != v14; v15 += 2 )
      {
        v17 = *k;
        k += 2;
        *v15 = v17;
        v15[1] = *(k - 1);
      }
      *(_DWORD *)(this + 72) = v15;
      v21 = -1;
      LeaveCriticalSection(v6);
    }
  }
}

/* ===== sub_620437F0 ===== */
/* 620437F0..6204380E  30 B */
char *__thiscall sub_620437F0(char *this, char a2)
{
  sub_620418A0(this);
  if ( (a2 & 1) != 0 )
    sub_62046130(this);
  return this;
}

/* ===== sub_62043810 ===== */
/* 62043810..6204397D  365 B */
char *__thiscall sub_62043810(int *this, int a2)
{
  int *v3; // esi
  _DWORD *v4; // ebx
  int *v5; // edi
  int v6; // eax
  char *v8; // eax
  int v10; // ecx
  int v11; // eax
  int v12; // edi
  int v13; // ebp
  _DWORD *v14; // edi
  int v15; // edx
  _DWORD *v16; // esi
  int v17; // eax
  int v18; // [esp-10h] [ebp-40h]
  int v19; // [esp-10h] [ebp-40h]
  int v20; // [esp-Ch] [ebp-3Ch]
  char *v21; // [esp+Ch] [ebp-24h] BYREF
  int v22; // [esp+10h] [ebp-20h] BYREF
  char *v23; // [esp+14h] [ebp-1Ch]
  _DWORD *v24; // [esp+18h] [ebp-18h] BYREF
  _DWORD *v25; // [esp+1Ch] [ebp-14h]
  _DWORD v26[2]; // [esp+20h] [ebp-10h] BYREF
  _DWORD v27[2]; // [esp+28h] [ebp-8h] BYREF
  _DWORD *v28; // [esp+34h] [ebp+4h]

  v22 = a2;
  v3 = this + 15;
  v20 = this[18];
  v18 = this[17];
  v23 = 0;
  sub_62045D80(&v24, v18, v20, &v22);
  v4 = v24;
  if ( v24 == v25 )
  {
    v28 = (_DWORD *)v3[3];
    v4 = v28;
  }
  else
  {
    v28 = v24;
  }
  if ( v4 == (_DWORD *)this[18] )
    return 0;
  v5 = (int *)v4[1];
  v6 = *v5;
  if ( (*v5 & 0x20000) == 0 )
    return (char *)v5;
  BYTE1(v6) |= 1u;
  *v5 = v6;
  v8 = sub_62041E70((_WORD *)v4[1]);
  v21 = v8;
  if ( !v8 )
    return (char *)v5;
  if ( (*v3)++ == -1 )
    *v3 = 1;
  v10 = *v3;
  v23 = v8;
  v11 = v3[3];
  v22 = v10;
  sub_62045D80(v26, v3[2], v11, &v22);
  v12 = v26[0];
  if ( v26[0] == v26[1] )
  {
    v13 = v3[2];
    sub_62045810(v26[0], 1, &v22);
    v4 = v28;
    v14 = (_DWORD *)(v3[2] + 8 * ((v12 - v13) >> 3));
  }
  else
  {
    v14 = (_DWORD *)sub_62045030(&v21);
  }
  v15 = v3[3];
  v24 = (_DWORD *)*v4;
  v19 = v3[2];
  v25 = 0;
  sub_62045D80(v27, v19, v15, &v24);
  if ( v27[0] == v27[1] )
    v16 = (_DWORD *)v3[3];
  else
    v16 = (_DWORD *)v27[0];
  v17 = v16[1];
  v16[1] = v14[1];
  v14[1] = v17;
  *(_DWORD *)(v16[1] + 12) = *v16;
  *(_DWORD *)(v14[1] + 12) = *v14;
  return v21;
}

/* ===== ??0CDS@@QAE@XZ ===== */
/* 62043980..62043A45  197 B */
CDS *__thiscall CDS::CDS(CDS *this)
{
  int v2; // ebx
  char *v3; // eax

  *((_DWORD *)this + 1) = 0;
  v2 = sub_620460E0(1u);
  if ( v2 )
  {
    if ( !InterlockedIncrement(&Addend) )
    {
      InterlockedIncrement(&Addend);
      v3 = (char *)sub_620460E0(0x60u);
      if ( v3 )
      {
        ArgList = sub_62042F90(v3);
        *(_DWORD *)this = v2;
        return this;
      }
      ArgList = 0;
    }
    *(_DWORD *)this = v2;
    return this;
  }
  else
  {
    *(_DWORD *)this = 0;
    return this;
  }
}

/* ===== ??0CDS@@QAE@ABV0@@Z ===== */
/* 62043A50..62043B1C  204 B */
CDS *__thiscall CDS::CDS(CDS *this, const struct CDS *a2)
{
  int v3; // ebx
  char *v4; // eax

  *((_DWORD *)this + 1) = *((_DWORD *)a2 + 1);
  v3 = sub_620460E0(1u);
  if ( v3 )
  {
    if ( !InterlockedIncrement(&Addend) )
    {
      InterlockedIncrement(&Addend);
      v4 = (char *)sub_620460E0(0x60u);
      if ( v4 )
      {
        ArgList = sub_62042F90(v4);
        *(_DWORD *)this = v3;
        return this;
      }
      ArgList = 0;
    }
    *(_DWORD *)this = v3;
    return this;
  }
  else
  {
    *(_DWORD *)this = 0;
    return this;
  }
}

/* ===== ??1CDS@@QAE@XZ ===== */
/* 62043B20..62043B70  80 B */
void __thiscall CDS::~CDS(void **this)
{
  void *v1; // edi
  void *v2; // esi

  v1 = *this;
  if ( *this )
  {
    if ( !InterlockedDecrement(&Addend) )
    {
      InterlockedDecrement(&Addend);
      v2 = ArgList;
      if ( ArgList )
      {
        sub_62043110((char *)ArgList);
        sub_62046130(v2);
      }
      ArgList = 0;
    }
    sub_62046130(v1);
  }
}

/* ===== ?Init@CDS@@QAEHPAUHWND__@@KK@Z ===== */
/* 62043B70..62043B9D  45 B */
BOOL __thiscall CDS::Init(CDS *this, HWND a2, unsigned int a3, void *a4)
{
  int v5; // eax

  v5 = sub_62043340((char *)ArgList, (int)a2, a3, a4);
  *((_DWORD *)this + 1) = v5;
  return v5 == 0;
}

/* ===== ?OpenWave@CDS@@QBEPAXPBDK@Z ===== */
/* 62043BA0..62043BD2  50 B */
void *__thiscall CDS::OpenWave(CDS *this, const char *a2, unsigned int a3)
{
  int v4; // [esp+4h] [ebp-4h] BYREF

  v4 = 0;
  *((_DWORD *)this + 1) = sub_62043BE0(&v4, a2, a3);
  return (void *)v4;
}

/* ===== sub_62043BE0 ===== */
/* 62043BE0..62043D82  418 B */
int __thiscall sub_62043BE0(int this, _DWORD *a2, int a3, char *a4)
{
  struct _RTL_CRITICAL_SECTION *v5; // edi
  int v6; // ecx
  unsigned int v7; // eax
  _DWORD *v8; // eax
  char *v9; // eax
  int v10; // ebp
  _DWORD *v11; // edi
  int v12; // eax
  int v13; // edx
  int v14; // eax
  int v15; // esi
  int v16; // ebx
  _DWORD *v17; // eax
  struct _RTL_CRITICAL_SECTION *v18; // edi
  char *v20; // esi
  char v21; // [esp-14h] [ebp-48h] BYREF
  LPSTR v22; // [esp-10h] [ebp-44h]
  int v23; // [esp-Ch] [ebp-40h]
  int v24; // [esp-8h] [ebp-3Ch]
  BOOL v25; // [esp-4h] [ebp-38h]
  char *v26; // [esp+10h] [ebp-24h] BYREF
  LPCRITICAL_SECTION lpCriticalSection; // [esp+14h] [ebp-20h]
  _DWORD v28[2]; // [esp+18h] [ebp-1Ch] BYREF
  _DWORD v29[2]; // [esp+20h] [ebp-14h] BYREF
  int v30; // [esp+30h] [ebp-4h]

  v5 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  lpCriticalSection = (LPCRITICAL_SECTION)(this + 36);
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v6 = *(_DWORD *)(this + 68);
  v30 = 0;
  if ( v6 )
    v7 = (*(_DWORD *)(this + 72) - v6) >> 3;
  else
    v7 = 0;
  if ( v7 < *(_DWORD *)(this + 32)
    && ((v8 = (_DWORD *)sub_620460E0(0x134u), v28[0] = v8, LOBYTE(v30) = 1, !v8)
      ? (v9 = 0)
      : (v9 = (char *)sub_620417F0(v8)),
        LOBYTE(v30) = 0,
        (v26 = v9) != 0) )
  {
    v25 = a4 == (char *)6;
    a4 = &v21;
    sub_62044EE0(a3, &a4);
    v10 = sub_620419E0(v26, *(_DWORD *)(this + 8), v21, v22, v23, v24, v25);
    if ( v10 )
    {
      v20 = v26;
      if ( v26 )
      {
        sub_620418A0(v26);
        sub_62046130(v20);
      }
      v25 = (BOOL)v5;
      *a2 = 0;
      LeaveCriticalSection((LPCRITICAL_SECTION)v25);
      return v10;
    }
    else
    {
      v11 = (_DWORD *)(this + 60);
      v12 = *(_DWORD *)(this + 60) + 1;
      *(_DWORD *)(this + 60) = v12;
      if ( !v12 )
        *v11 = 1;
      v28[0] = *v11;
      v13 = *(_DWORD *)(this + 72);
      v28[1] = v26;
      v14 = *(_DWORD *)(this + 68);
      v25 = 0;
      sub_62045D80(v29, v14, v13, v28);
      v15 = v29[0];
      if ( v29[0] == v29[1] )
      {
        v16 = v11[2];
        sub_62045810(v29[0], 1, v28);
        v17 = (_DWORD *)(v11[2] + 8 * ((v15 - v16) >> 3));
      }
      else
      {
        v17 = (_DWORD *)sub_62045030(&v26);
      }
      v18 = lpCriticalSection;
      *((_DWORD *)v26 + 3) = *v17;
      v25 = (BOOL)v18;
      *a2 = *((_DWORD *)v26 + 3);
      LeaveCriticalSection((LPCRITICAL_SECTION)v25);
      return 0;
    }
  }
  else
  {
    LeaveCriticalSection(v5);
    return 838860798;
  }
}

/* ===== ?CopyWave@CDS@@QBEPAXPAX@Z ===== */
/* 62043D90..62043DBD  45 B */
void *__thiscall CDS::CopyWave(CDS *this, void *a2)
{
  int v3; // [esp+4h] [ebp-4h] BYREF

  v3 = 0;
  *((_DWORD *)this + 1) = sub_62043DC0(&v3, a2);
  return (void *)v3;
}

/* ===== sub_62043DC0 ===== */
/* 62043DC0..62043EE9  297 B */
int __thiscall sub_62043DC0(int this, _DWORD *a2, unsigned int a3)
{
  struct _RTL_CRITICAL_SECTION *v4; // ebp
  _WORD *v5; // eax
  char *v6; // eax
  int *v7; // edi
  int v8; // ecx
  int v9; // ecx
  int v10; // eax
  int v11; // esi
  int v12; // ebx
  _DWORD *v13; // eax
  _DWORD v15[2]; // [esp+Ch] [ebp-1Ch] BYREF
  _DWORD v16[5]; // [esp+14h] [ebp-14h] BYREF

  v4 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v16[4] = 0;
  v5 = (_WORD *)sub_62043260((_DWORD *)this, a3);
  if ( v5 && (v6 = sub_62041E70(v5), (a3 = (unsigned int)v6) != 0) )
  {
    v7 = (int *)(this + 60);
    v8 = *(_DWORD *)(this + 60) + 1;
    *(_DWORD *)(this + 60) = v8;
    if ( !v8 )
      *v7 = 1;
    v9 = *v7;
    v15[1] = v6;
    v10 = *(_DWORD *)(this + 72);
    v15[0] = v9;
    sub_62045D80(v16, *(_DWORD *)(this + 68), v10, v15);
    v11 = v16[0];
    if ( v16[0] == v16[1] )
    {
      v12 = v7[2];
      sub_62045810(v16[0], 1, v15);
      v13 = (_DWORD *)(v7[2] + 8 * ((v11 - v12) >> 3));
    }
    else
    {
      v13 = (_DWORD *)sub_62045030(&a3);
    }
    *(_DWORD *)(a3 + 12) = *v13;
    *a2 = *(_DWORD *)(a3 + 12);
    LeaveCriticalSection(v4);
    return 0;
  }
  else
  {
    *a2 = 0;
    LeaveCriticalSection(v4);
    return 838860798;
  }
}

/* ===== ?PlayWave@CDS@@QBEHPAXKK@Z ===== */
/* 62043EF0..62043F1D  45 B */
BOOL __thiscall CDS::PlayWave(CDS *this, void *a2, unsigned int a3, unsigned int a4)
{
  int v5; // eax

  v5 = sub_62043F20(a2, a3, a4);
  *((_DWORD *)this + 1) = v5;
  return v5 == 0;
}

/* ===== sub_62043F20 ===== */
/* 62043F20..62043FAE  142 B */
int __thiscall sub_62043F20(int this, int a2, char a3, unsigned int a4)
{
  struct _RTL_CRITICAL_SECTION *v5; // edi
  char *v6; // eax
  int v7; // esi

  v5 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v6 = sub_62043810((int *)this, a2);
  if ( v6 )
  {
    v7 = sub_620425C0((int)v6, a3, a4);
    LeaveCriticalSection(v5);
    return v7;
  }
  else
  {
    LeaveCriticalSection(v5);
    return -234881025;
  }
}

/* ===== ?PauseWave@CDS@@QBEHPAX@Z ===== */
/* 62043FB0..62043FD3  35 B */
BOOL __thiscall CDS::PauseWave(CDS *this, void *a2)
{
  int v3; // eax

  v3 = sub_62043FE0(a2);
  *((_DWORD *)this + 1) = v3;
  return v3 == 0;
}

/* ===== sub_62043FE0 ===== */
/* 62043FE0..62044064  132 B */
int __thiscall sub_62043FE0(int this, int a2)
{
  struct _RTL_CRITICAL_SECTION *v3; // edi
  char *v4; // eax
  int v5; // esi

  v3 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v4 = sub_62043810((int *)this, a2);
  if ( v4 )
  {
    v5 = sub_62042890((_DWORD **)v4);
    LeaveCriticalSection(v3);
    return v5;
  }
  else
  {
    LeaveCriticalSection(v3);
    return -234881025;
  }
}

/* ===== ?StopWave@CDS@@QBEHPAX@Z ===== */
/* 62044070..62044093  35 B */
BOOL __thiscall CDS::StopWave(CDS *this, void *a2)
{
  int v3; // eax

  v3 = sub_620440A0(a2);
  *((_DWORD *)this + 1) = v3;
  return v3 == 0;
}

/* ===== sub_620440A0 ===== */
/* 620440A0..620441A0  256 B */
int __thiscall sub_620440A0(int this, unsigned int a2)
{
  struct _RTL_CRITICAL_SECTION *v3; // edi
  float *v4; // eax
  float v5; // edx
  int v6; // esi
  int v8; // edx
  int v9; // esi

  v3 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v4 = (float *)sub_62043260((_DWORD *)this, a2);
  if ( v4 )
  {
    v5 = *v4;
    if ( (*(_DWORD *)v4 & 0x7F000000) != 0 )
    {
      if ( (LODWORD(v5) & 0x20000) != 0
        || (v8 = LODWORD(v5) | 0x30000, *(_DWORD *)v4 = v8, (v8 & 0x200) != 0) && (v8 & 0x40) == 0
        || (v8 & 0x7F000000) != 0x1000000 )
      {
        LeaveCriticalSection(v3);
        return 0;
      }
      else
      {
        v9 = sub_62042A00(v4, -4700, 0x64u);
        LeaveCriticalSection(v3);
        return v9;
      }
    }
    else
    {
      v6 = sub_620428C0(v4);
      LeaveCriticalSection(v3);
      return v6;
    }
  }
  else
  {
    LeaveCriticalSection(v3);
    return -234881025;
  }
}

/* ===== ?CloseWave@CDS@@QBEHPAX@Z ===== */
/* 620441A0..620441C3  35 B */
BOOL __thiscall CDS::CloseWave(CDS *this, void *a2)
{
  int v3; // eax

  v3 = sub_620441D0(a2);
  *((_DWORD *)this + 1) = v3;
  return v3 == 0;
}

/* ===== sub_620441D0 ===== */
/* 620441D0..62044374  420 B */
int __thiscall sub_620441D0(int this, unsigned int a2)
{
  struct _RTL_CRITICAL_SECTION *v3; // edi
  int v4; // eax
  int v5; // ecx
  int v6; // eax
  int *v7; // ecx
  int v8; // edx
  unsigned int *v9; // eax
  int v10; // esi
  float *v12; // eax
  float *v13; // ecx
  float v14; // eax
  int v15; // ebx
  int v16; // eax
  int v17; // ebx
  struct _RTL_CRITICAL_SECTION *lpCriticalSection; // [esp+10h] [ebp-20h]
  _DWORD v19[2]; // [esp+14h] [ebp-1Ch] BYREF
  _DWORD v20[2]; // [esp+1Ch] [ebp-14h] BYREF
  int v21; // [esp+2Ch] [ebp-4h]

  v3 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  lpCriticalSection = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v4 = *(_DWORD *)(this + 72);
  v5 = *(_DWORD *)(this + 68);
  v21 = 0;
  v19[1] = 0;
  v19[0] = a2;
  sub_62045D80(v20, v5, v4, v19);
  v6 = v20[0];
  if ( v20[0] == v20[1] )
    v6 = *(_DWORD *)(this + 72);
  if ( v6 == *(_DWORD *)(this + 72) )
  {
    LeaveCriticalSection(lpCriticalSection);
    return -234881025;
  }
  else
  {
    v7 = *(int **)(v6 + 4);
    v8 = *v7;
    BYTE1(v8) = BYTE1(*v7) | 1;
    *v7 = v8;
    v9 = *(unsigned int **)(v6 + 4);
    if ( (*v9 & 0x7F000000) != 0 )
    {
      if ( (*v9 & 0x20000) != 0 )
      {
        LeaveCriticalSection(lpCriticalSection);
        return 0;
      }
      else
      {
        EnterCriticalSection(v3);
        LOBYTE(v21) = 1;
        v12 = (float *)sub_62043260((_DWORD *)this, a2);
        v13 = v12;
        if ( v12 )
        {
          v14 = *v12;
          if ( (*(_DWORD *)v13 & 0x7F000000) != 0 )
          {
            if ( (LODWORD(v14) & 0x20000) != 0
              || (v16 = LODWORD(v14) | 0x30000, *(_DWORD *)v13 = v16, (v16 & 0x200) != 0) && (v16 & 0x40) == 0
              || (v16 & 0x7F000000) != 0x1000000 )
            {
              LeaveCriticalSection(v3);
              LeaveCriticalSection(lpCriticalSection);
              return 0;
            }
            else
            {
              v17 = sub_62042A00(v13, -4700, 0x64u);
              LeaveCriticalSection(v3);
              LeaveCriticalSection(lpCriticalSection);
              return v17;
            }
          }
          else
          {
            v15 = sub_620428C0(v13);
            LeaveCriticalSection(v3);
            LeaveCriticalSection(lpCriticalSection);
            return v15;
          }
        }
        else
        {
          LeaveCriticalSection(v3);
          LeaveCriticalSection(lpCriticalSection);
          return -234881025;
        }
      }
    }
    else
    {
      v10 = sub_62042910(v9);
      LeaveCriticalSection(lpCriticalSection);
      return v10;
    }
  }
}

/* ===== ?IsPlaying@CDS@@QBEHPAX@Z ===== */
/* 62044380..62044393  19 B */
int __thiscall CDS::IsPlaying(CDS *this, void *a2)
{
  return sub_620443A0(a2);
}

/* ===== sub_620443A0 ===== */
/* 620443A0..62044421  129 B */
BOOL __thiscall sub_620443A0(int this, unsigned int a2)
{
  struct _RTL_CRITICAL_SECTION *v3; // edi
  int *v4; // eax
  BOOL v5; // esi

  v3 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v4 = (int *)sub_62043260((_DWORD *)this, a2);
  if ( v4 )
  {
    v5 = sub_62042870(v4);
    LeaveCriticalSection(v3);
    return v5;
  }
  else
  {
    LeaveCriticalSection(v3);
    return 0;
  }
}

/* ===== ?IsInEffect@CDS@@QBEHPAX@Z ===== */
/* 62044430..62044443  19 B */
BOOL __thiscall CDS::IsInEffect(CDS *this, void *a2)
{
  return sub_620443A0((int)ArgList, (unsigned int)a2);
}

/* ===== ?SetFadeOut@CDS@@QBEHPAXK@Z ===== */
/* 62044450..62044478  40 B */
BOOL __thiscall CDS::SetFadeOut(CDS *this, void *a2, unsigned int a3)
{
  int v4; // eax

  v4 = sub_62044480(a2, a3);
  *((_DWORD *)this + 1) = v4;
  return v4 == 0;
}

/* ===== sub_62044480 ===== */
/* 62044480..6204453C  188 B */
int __thiscall sub_62044480(int this, unsigned int a2, unsigned int a3)
{
  struct _RTL_CRITICAL_SECTION *v4; // esi
  float *v5; // eax
  int v6; // edi

  v4 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v5 = (float *)sub_62043260((_DWORD *)this, a2);
  if ( v5 )
  {
    if ( (*(_DWORD *)v5 & 0x20000) != 0 )
    {
      LeaveCriticalSection(v4);
      return 0;
    }
    else
    {
      *(_DWORD *)v5 |= 0x10000u;
      v6 = sub_62042A00(v5, -4700, a3);
      LeaveCriticalSection(v4);
      return v6;
    }
  }
  else
  {
    LeaveCriticalSection(v4);
    return -234881025;
  }
}

/* ===== ?GetVolume@CDS@@QBEHPAXPAJ@Z ===== */
/* 62044540..62044568  40 B */
BOOL __thiscall CDS::GetVolume(CDS *this, void *a2, int *a3)
{
  int v4; // eax

  v4 = sub_62044570(a2, a3);
  *((_DWORD *)this + 1) = v4;
  return v4 == 0;
}

/* ===== sub_62044570 ===== */
/* 62044570..620445F8  136 B */
int __thiscall sub_62044570(int this, unsigned int a2, _DWORD *a3)
{
  struct _RTL_CRITICAL_SECTION *v4; // edi
  _DWORD *v5; // eax

  v4 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v5 = (_DWORD *)sub_62043260((_DWORD *)this, a2);
  if ( v5 )
  {
    *a3 = sub_620429B0(v5);
    LeaveCriticalSection(v4);
    return 0;
  }
  else
  {
    LeaveCriticalSection(v4);
    return -234881025;
  }
}

/* ===== ?SetVolume@CDS@@QBEHPAXJHK@Z ===== */
/* 62044600..62044632  50 B */
BOOL __thiscall CDS::SetVolume(CDS *this, void *a2, int a3, int a4, unsigned int a5)
{
  int v6; // eax

  v6 = sub_62044640(a2, a3, a4, a5);
  *((_DWORD *)this + 1) = v6;
  return v6 == 0;
}

/* ===== sub_62044640 ===== */
/* 62044640..62044745  261 B */
int __thiscall sub_62044640(int this, int a2, int a3, int a4, unsigned int a5)
{
  struct _RTL_CRITICAL_SECTION *v6; // edi
  char *v7; // esi
  int v8; // eax
  int v9; // esi

  v6 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v7 = sub_62043810((int *)this, a2);
  if ( !v7 )
    goto LABEL_16;
  if ( a4 == -4700 )
  {
    v8 = a3 - 4700;
    goto LABEL_8;
  }
  if ( !a4 )
  {
    v8 = -a3;
    goto LABEL_8;
  }
  if ( a4 != 1 )
  {
LABEL_16:
    LeaveCriticalSection(v6);
    return -234881025;
  }
  v8 = (int)sub_620429B0(v7) + a3;
LABEL_8:
  if ( v8 >= -4700 )
  {
    if ( v8 > 0 )
      v8 = 0;
  }
  else
  {
    v8 = -4700;
  }
  if ( a5 )
    v9 = sub_62042A00((float *)v7, v8, a5);
  else
    v9 = sub_620429D0(v7, v8);
  LeaveCriticalSection(v6);
  return v9;
}

/* ===== ?GetBufferParams@CDS@@QBEHPAXPAU_DS3DBUFFER@@@Z ===== */
/* 62044750..62044778  40 B */
BOOL __thiscall CDS::GetBufferParams(CDS *this, void *a2, struct _DS3DBUFFER *a3)
{
  int v4; // eax

  v4 = sub_62044780(a2, a3);
  *((_DWORD *)this + 1) = v4;
  return v4 == 0;
}

/* ===== sub_62044780 ===== */
/* 62044780..62044809  137 B */
int __thiscall sub_62044780(int this, unsigned int a2, int a3)
{
  struct _RTL_CRITICAL_SECTION *v4; // edi
  int (__stdcall ****v5)(_DWORD, int *, _DWORD *); // eax
  int v6; // esi

  v4 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v5 = (int (__stdcall ****)(_DWORD, int *, _DWORD *))sub_62043260((_DWORD *)this, a2);
  if ( v5 )
  {
    v6 = sub_62042B80(v5, a3);
    LeaveCriticalSection(v4);
    return v6;
  }
  else
  {
    LeaveCriticalSection(v4);
    return -234881025;
  }
}

/* ===== ?SetBufferParams@CDS@@QBEHPAXPBU_DS3DBUFFER@@K@Z ===== */
/* 62044810..6204483D  45 B */
BOOL __thiscall CDS::SetBufferParams(CDS *this, void *a2, const struct _DS3DBUFFER *a3, unsigned int a4)
{
  int v5; // eax

  v5 = sub_62044840(a2, a3, a4);
  *((_DWORD *)this + 1) = v5;
  return v5 == 0;
}

/* ===== sub_62044840 ===== */
/* 62044840..620448CE  142 B */
int __thiscall sub_62044840(int this, int a2, int a3, int a4)
{
  struct _RTL_CRITICAL_SECTION *v5; // edi
  char *v6; // eax
  int v7; // esi

  v5 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v6 = sub_62043810((int *)this, a2);
  if ( v6 )
  {
    v7 = sub_62042BD0((int (__stdcall ****)(_DWORD, int *, _DWORD *))v6, a3, a4);
    LeaveCriticalSection(v5);
    return v7;
  }
  else
  {
    LeaveCriticalSection(v5);
    return -234881025;
  }
}

/* ===== ?GetListenerParams@CDS@@QBEHPAU_DS3DLISTENER@@@Z ===== */
/* 620448D0..620448F3  35 B */
BOOL __thiscall CDS::GetListenerParams(CDS *this, struct _DS3DLISTENER *a2)
{
  int v3; // eax

  v3 = sub_62044900(a2);
  *((_DWORD *)this + 1) = v3;
  return v3 == 0;
}

/* ===== sub_62044900 ===== */
/* 62044900..620449C1  193 B */
int __thiscall sub_62044900(char *this, int a2)
{
  struct _RTL_CRITICAL_SECTION *v3; // edi
  char v4; // al
  _DWORD v6[5]; // [esp+14h] [ebp-14h] BYREF

  v3 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  v6[1] = this + 36;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v4 = *this;
  v6[4] = 0;
  if ( (v4 & 1) != 0 )
  {
    if ( (***((int (__stdcall ****)(_DWORD, int *, _DWORD *))this + 3))(*((_DWORD *)this + 3), dword_62053EA4, v6) < 0 )
    {
      LeaveCriticalSection(v3);
      return -234881029;
    }
    else
    {
      (*(void (__stdcall **)(_DWORD, int))(*(_DWORD *)v6[0] + 12))(v6[0], a2);
      (*(void (__stdcall **)(_DWORD))(*(_DWORD *)v6[0] + 8))(v6[0]);
      LeaveCriticalSection(v3);
      return 0;
    }
  }
  else
  {
    LeaveCriticalSection(v3);
    return -234881028;
  }
}

/* ===== ?SetListenerParams@CDS@@QBEHPBU_DS3DLISTENER@@K@Z ===== */
/* 620449D0..620449F8  40 B */
BOOL __thiscall CDS::SetListenerParams(CDS *this, const struct _DS3DLISTENER *a2, unsigned int a3)
{
  int v4; // eax

  v4 = sub_62044A00(a2, a3);
  *((_DWORD *)this + 1) = v4;
  return v4 == 0;
}

/* ===== sub_62044A00 ===== */
/* 62044A00..62044AC6  198 B */
int __thiscall sub_62044A00(char *this, int a2, int a3)
{
  struct _RTL_CRITICAL_SECTION *v4; // edi
  char v5; // al
  _DWORD v7[5]; // [esp+18h] [ebp-14h] BYREF

  v4 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  v7[1] = this + 36;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v5 = *this;
  v7[4] = 0;
  if ( (v5 & 1) != 0 )
  {
    if ( (***((int (__stdcall ****)(_DWORD, int *, _DWORD *))this + 3))(*((_DWORD *)this + 3), dword_62053EA4, v7) < 0 )
    {
      LeaveCriticalSection(v4);
      return -234881029;
    }
    else
    {
      (*(void (__stdcall **)(_DWORD, int, int))(*(_DWORD *)v7[0] + 40))(v7[0], a2, a3);
      (*(void (__stdcall **)(_DWORD))(*(_DWORD *)v7[0] + 8))(v7[0]);
      LeaveCriticalSection(v4);
      return 0;
    }
  }
  else
  {
    LeaveCriticalSection(v4);
    return -234881028;
  }
}

/* ===== ?CommitDeferredSettings@CDS@@QBEHXZ ===== */
/* 62044AD0..62044AEC  28 B */
BOOL __thiscall CDS::CommitDeferredSettings(CDS *this)
{
  int v2; // eax

  v2 = sub_62044AF0(ArgList);
  *((_DWORD *)this + 1) = v2;
  return v2 == 0;
}

/* ===== sub_62044AF0 ===== */
/* 62044AF0..62044BA6  182 B */
int __thiscall sub_62044AF0(char *this)
{
  struct _RTL_CRITICAL_SECTION *v2; // edi
  char v3; // al
  _DWORD v5[5]; // [esp+10h] [ebp-14h] BYREF

  v2 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  v5[1] = this + 36;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v3 = *this;
  v5[4] = 0;
  if ( (v3 & 1) != 0 )
  {
    if ( (***((int (__stdcall ****)(_DWORD, int *, _DWORD *))this + 3))(*((_DWORD *)this + 3), dword_62053EA4, v5) < 0 )
    {
      LeaveCriticalSection(v2);
      return -234881029;
    }
    else
    {
      (*(void (__stdcall **)(_DWORD))(*(_DWORD *)v5[0] + 68))(v5[0]);
      (*(void (__stdcall **)(_DWORD))(*(_DWORD *)v5[0] + 8))(v5[0]);
      LeaveCriticalSection(v2);
      return 0;
    }
  }
  else
  {
    LeaveCriticalSection(v2);
    return -234881028;
  }
}

/* ===== ?GetDefaultFrequency@CDS@@QBEKXZ ===== */
/* 62044BB0..62044BCC  28 B */
BOOL __thiscall CDS::GetDefaultFrequency(CDS *this)
{
  int v2; // eax

  v2 = sub_62044BD0(ArgList);
  *((_DWORD *)this + 1) = v2;
  return v2 == 0;
}

/* ===== sub_62044BD0 ===== */
/* 62044BD0..62044C35  101 B */
int __thiscall sub_62044BD0(char *this)
{
  struct _RTL_CRITICAL_SECTION *v2; // edi
  int v3; // esi
  _DWORD v5[5]; // [esp+8h] [ebp-14h] BYREF

  v2 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  v5[1] = this + 36;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v5[4] = 0;
  v5[0] = 0;
  if ( (*this & 1) != 0 )
    (*(void (__stdcall **)(_DWORD, _DWORD *))(**((_DWORD **)this + 3) + 32))(*((_DWORD *)this + 3), v5);
  v3 = v5[0];
  LeaveCriticalSection(v2);
  return v3;
}

/* ===== ?GetFrequency@CDS@@QBEHPAXPAK@Z ===== */
/* 62044C40..62044C68  40 B */
BOOL __thiscall CDS::GetFrequency(CDS *this, void *a2, unsigned int *a3)
{
  int v4; // eax

  v4 = sub_62044C70(a2, a3);
  *((_DWORD *)this + 1) = v4;
  return v4 == 0;
}

/* ===== sub_62044C70 ===== */
/* 62044C70..62044CF9  137 B */
int __thiscall sub_62044C70(int this, unsigned int a2, int a3)
{
  struct _RTL_CRITICAL_SECTION *v4; // edi
  _DWORD **v5; // eax
  int v6; // esi

  v4 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v5 = (_DWORD **)sub_62043260((_DWORD *)this, a2);
  if ( v5 )
  {
    v6 = sub_62042C30(v5, a3);
    LeaveCriticalSection(v4);
    return v6;
  }
  else
  {
    LeaveCriticalSection(v4);
    return -234881025;
  }
}

/* ===== ?SetFrequency@CDS@@QBEHPAXK@Z ===== */
/* 62044D00..62044D28  40 B */
BOOL __thiscall CDS::SetFrequency(CDS *this, void *a2, unsigned int a3)
{
  int v4; // eax

  v4 = sub_62044D30(a2, a3);
  *((_DWORD *)this + 1) = v4;
  return v4 == 0;
}

/* ===== sub_62044D30 ===== */
/* 62044D30..62044DB9  137 B */
int __thiscall sub_62044D30(int this, int a2, int a3)
{
  struct _RTL_CRITICAL_SECTION *v4; // edi
  char *v5; // eax
  int v6; // esi

  v4 = (struct _RTL_CRITICAL_SECTION *)(this + 36);
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 36));
  v5 = sub_62043810((int *)this, a2);
  if ( v5 )
  {
    v6 = sub_62042C60((_DWORD **)v5, a3);
    LeaveCriticalSection(v4);
    return v6;
  }
  else
  {
    LeaveCriticalSection(v4);
    return -234881025;
  }
}

/* ===== sub_62044DC0 ===== */
/* 62044DC0..62044EDA  282 B */
void *__thiscall sub_62044DC0(void *this, void *a2)
{
  unsigned int v3; // ebp
  int v4; // esi
  int v5; // eax
  int v6; // ebp
  int *v8; // eax
  int *v9; // eax
  int *v10; // esi

  *(_BYTE *)this = *(_BYTE *)a2;
  *((_DWORD *)this + 1) = 0;
  *((_DWORD *)this + 2) = 0;
  *((_DWORD *)this + 3) = 0;
  v3 = *((_DWORD *)a2 + 2);
  if ( this == a2 )
  {
    v4 = -1;
    if ( v3 )
      std::_Xran();
    std::string::_Split(this);
    v5 = *((_DWORD *)this + 2);
    if ( v5 != -1 )
      v4 = *((_DWORD *)this + 2);
    if ( v4 )
    {
      memcpy(*((void **)this + 1), (const void *)(*((_DWORD *)this + 1) + v4), v5 - v4);
      v6 = *((_DWORD *)this + 2) - v4;
      if ( (unsigned __int8)sub_620456F0(v6, 0) )
        std::string::_Eos(v6);
    }
    std::string::_Split(this);
    return this;
  }
  else
  {
    if ( !v3 )
      goto LABEL_24;
    v8 = (int *)*((_DWORD *)a2 + 1);
    if ( !v8 )
      v8 = &dword_62053214;
    if ( *((_BYTE *)v8 - 1) < 0xFEu )
    {
      *((_DWORD *)this + 1) = 0;
      *((_DWORD *)this + 2) = 0;
      *((_DWORD *)this + 3) = 0;
      v9 = (int *)*((_DWORD *)a2 + 1);
      if ( !v9 )
        v9 = &dword_62053214;
      *((_DWORD *)this + 1) = v9;
      *((_DWORD *)this + 2) = *((_DWORD *)a2 + 2);
      *((_DWORD *)this + 3) = *((_DWORD *)a2 + 3);
      ++*((_BYTE *)v9 - 1);
      return this;
    }
    else
    {
LABEL_24:
      if ( (unsigned __int8)sub_620456F0(v3, 1) )
      {
        v10 = (int *)*((_DWORD *)a2 + 1);
        if ( !v10 )
          v10 = &dword_62053214;
        qmemcpy(*((void **)this + 1), v10, v3);
        std::string::_Eos(v3);
      }
      return this;
    }
  }
}

/* ===== sub_62044EE0 ===== */
/* 62044EE0..62044F9D  189 B */
void *__thiscall sub_62044EE0(void *this, const char *a2, _BYTE *a3)
{
  unsigned int v4; // kr04_4
  unsigned int v5; // ebx
  int v6; // ecx
  char v7; // al
  unsigned int v9; // eax
  int v10; // eax

  *(_BYTE *)this = *a3;
  *((_DWORD *)this + 1) = 0;
  *((_DWORD *)this + 2) = 0;
  *((_DWORD *)this + 3) = 0;
  v4 = strlen(a2) + 1;
  v5 = v4 - 1;
  if ( v4 - 1 > 0xFFFFFFFD )
    std::_Xlen();
  v6 = *((_DWORD *)this + 1);
  if ( v6 )
  {
    v7 = *(_BYTE *)(v6 - 1);
    if ( v7 )
    {
      if ( v7 != -1 )
      {
        if ( v4 == 1 )
        {
          *(_BYTE *)(v6 - 1) = v7 - 1;
          std::string::_Tidy(0);
          return this;
        }
        goto LABEL_13;
      }
    }
  }
  if ( v4 == 1 )
  {
    std::string::_Tidy(1);
    return this;
  }
  v9 = *((_DWORD *)this + 3);
  if ( v9 > 0x1F || v9 < v5 )
  {
    std::string::_Tidy(1);
LABEL_13:
    sub_62045AA0(v5);
  }
  qmemcpy(*((void **)this + 1), a2, v5);
  v10 = *((_DWORD *)this + 1);
  *((_DWORD *)this + 2) = v5;
  *(_BYTE *)(v10 + v5) = 0;
  return this;
}

/* ===== ??1?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@std@@QAE@XZ ===== */
/* 62044FA0..62044FDE  62 B */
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
      LOBYTE(v2) = sub_62046130(v3);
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

/* ===== sub_62045010 ===== */
/* 62045010..62045023  19 B */
int __thiscall sub_62045010(_DWORD *this)
{
  int v1; // edx

  v1 = this[1];
  if ( v1 )
    return (this[2] - v1) >> 3;
  else
    return 0;
}

/* ===== sub_62045030 ===== */
/* 62045030..6204528A  602 B */
int __thiscall sub_62045030(int *this, int *a2)
{
  int v2; // eax
  int *v3; // ebp
  int v4; // edx
  unsigned int v5; // edi
  int v6; // esi
  unsigned int v7; // edx
  int *v8; // ebx
  int *v9; // edi
  int v10; // eax
  _DWORD *v11; // esi
  int v12; // edx
  int v13; // ecx
  int v14; // ebx
  int v15; // ebx
  int v16; // eax
  bool v17; // sf
  int v18; // ebp
  int v19; // eax
  int v20; // ebx
  int v21; // eax
  int *v23; // ecx
  int *v24; // eax
  _DWORD *v25; // ecx
  int *i; // eax
  int v27; // edx
  int *v28; // eax
  int *v29; // [esp+0h] [ebp-Ch]
  int v30; // [esp+0h] [ebp-Ch]
  int v31; // [esp+4h] [ebp-8h] BYREF
  int v32; // [esp+8h] [ebp-4h]
  int v33; // [esp+10h] [ebp+4h]

  v29 = this;
  v2 = *this + 1;
  *this = v2;
  if ( !v2 )
    *this = 1;
  v3 = (int *)this[2];
  v4 = *a2;
  v5 = *this;
  v6 = (this[3] - (int)v3) >> 3;
  v31 = *this;
  v32 = v4;
  if ( v6 <= 0 )
  {
LABEL_9:
    v9 = v3;
    goto LABEL_12;
  }
  while ( 1 )
  {
    v7 = v3[2 * (v6 / 2)];
    v8 = &v3[2 * (v6 / 2)];
    if ( v5 <= v7 )
      break;
    v3 = v8 + 2;
    v6 += -1 - v6 / 2;
LABEL_8:
    if ( v6 <= 0 )
      goto LABEL_9;
  }
  if ( v5 < v7 )
  {
    v6 /= 2;
    goto LABEL_8;
  }
  v9 = (int *)sub_62045ED0(v3, &v3[2 * (v6 / 2)], &v31);
  if ( v9 != (int *)sub_62045F20(v8 + 2, &v3[2 * v6], &v31) )
    return sub_62045030(a2);
  this = v29;
LABEL_12:
  v10 = this[3];
  v11 = this + 1;
  v12 = this[4] - v10;
  v13 = this[2];
  v14 = ((int)v9 - v13) >> 3;
  v30 = v14;
  if ( v12 >> 3 )
  {
    if ( (v10 - (int)v9) >> 3 )
    {
      sub_62045A60(v10 - 8, v10, v10);
      v25 = (_DWORD *)v11[2];
      for ( i = v25 - 2; i != v9; v25[1] = i[1] )
      {
        v27 = *(i - 2);
        i -= 2;
        v25 -= 2;
        *v25 = v27;
      }
      v28 = v9;
      do
      {
        *v28 = v31;
        v28[1] = v32;
        v28 += 2;
      }
      while ( v28 != v9 + 2 );
    }
    else
    {
      sub_62045A60(v9, v10, v9 + 2);
      sub_62045C80(v11[2], 1 - ((v11[2] - (int)v9) >> 3), &v31);
      v23 = (int *)v11[2];
      v24 = v9;
      if ( v9 != v23 )
      {
        do
        {
          *v24 = v31;
          v24[1] = v32;
          v24 += 2;
        }
        while ( v24 != v23 );
        v11[2] += 8;
        return v11[1] + 8 * v14;
      }
    }
    v11[2] += 8;
    return v11[1] + 8 * v14;
  }
  if ( v13 && (unsigned int)((v10 - v13) >> 3) > 1 )
    v15 = sub_62045580(v11);
  else
    v15 = 1;
  v16 = sub_62045580(v11);
  v17 = v15 + v16 < 0;
  v18 = v15 + v16;
  v19 = v15 + v16;
  if ( v17 )
    v19 = 0;
  v20 = sub_620460E0(8 * v19);
  v33 = sub_62045A60(v11[1], v9, v20);
  sub_62045C80(v33, 1, &v31);
  sub_62045A60(v9, v11[2], v33 + 8);
  nullsub_1(v11[1], v11[2]);
  sub_62046130((LPVOID)v11[1]);
  v11[3] = v20 + 8 * v18;
  v21 = sub_62045580(v11);
  v11[1] = v20;
  v11[2] = v20 + 8 * v21 + 8;
  return v11[1] + 8 * v30;
}

/* ===== sub_62045290 ===== */
/* 62045290..62045296  6 B */
void *sub_62045290()
{
  return ArgList;
}

/* ===== ?_Tidy@?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@std@@AAEX_N@Z ===== */
/* 620452A0..620452E8  72 B */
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
        LOBYTE(v2) = sub_62046130(v4);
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

/* ===== sub_620452F0 ===== */
/* 620452F0..62045533  579 B */
char *__thiscall sub_620452F0(int this, char *a2, unsigned int a3, _DWORD *a4)
{
  int v5; // edi
  char *result; // eax
  int v7; // edx
  unsigned int v8; // ecx
  int v9; // eax
  int v10; // eax
  _DWORD *v11; // ecx
  char *m; // eax
  _DWORD *v13; // eax
  unsigned int v14; // edx
  char *v15; // edi
  _DWORD *v16; // edx
  char *v17; // eax
  int v18; // ecx
  int v19; // eax
  int v20; // ebx
  char *v21; // edx
  char *v22; // ecx
  char *v23; // eax
  unsigned int j; // ebp
  char *v25; // ecx
  char *k; // eax
  int v27; // ebp
  _DWORD *v28; // edx
  char *i; // ecx
  _DWORD *v30; // ecx
  char *v31; // eax
  int v32; // edx
  int v34; // [esp+14h] [ebp-4h]
  int v35; // [esp+20h] [ebp+8h]

  v5 = this;
  result = *(char **)(this + 8);
  if ( (*(_DWORD *)(this + 12) - (int)result) >> 3 >= a3 )
  {
    if ( (result - a2) >> 3 >= a3 )
    {
      if ( a3 )
      {
        v27 = 8 * a3;
        v28 = *(_DWORD **)(this + 8);
        for ( i = &result[-8 * a3]; i != result; v28 += 2 )
        {
          if ( v28 )
          {
            *v28 = *(_DWORD *)i;
            v28[1] = *((_DWORD *)i + 1);
          }
          i += 8;
        }
        v30 = *(_DWORD **)(v5 + 8);
        v31 = (char *)&v30[v27 / 0xFFFFFFFC];
        if ( a2 != (char *)&v30[v27 / 0xFFFFFFFC] )
        {
          do
          {
            v32 = *((_DWORD *)v31 - 2);
            v31 -= 8;
            v30 -= 2;
            *v30 = v32;
            v30[1] = *((_DWORD *)v31 + 1);
          }
          while ( v31 != a2 );
        }
        for ( result = a2; result != &a2[v27]; result += 8 )
        {
          *(_DWORD *)result = *a4;
          *((_DWORD *)result + 1) = a4[1];
        }
        *(_DWORD *)(v5 + 8) += v27;
      }
    }
    else
    {
      v20 = 8 * a3;
      v21 = &a2[8 * a3];
      if ( a2 != result )
      {
        v22 = &v21[-v20];
        do
        {
          if ( v21 )
          {
            *(_DWORD *)v21 = *(_DWORD *)v22;
            *((_DWORD *)v21 + 1) = *((_DWORD *)v22 + 1);
            v5 = this;
          }
          v22 += 8;
          v21 += 8;
        }
        while ( v22 != result );
      }
      v23 = *(char **)(v5 + 8);
      for ( j = a3 - ((v23 - a2) >> 3); j; --j )
      {
        if ( v23 )
        {
          *(_DWORD *)v23 = *a4;
          *((_DWORD *)v23 + 1) = a4[1];
        }
        v23 += 8;
      }
      v25 = *(char **)(v5 + 8);
      for ( k = a2; k != v25; k += 8 )
      {
        *(_DWORD *)k = *a4;
        *((_DWORD *)k + 1) = a4[1];
      }
      result = (char *)(v20 + *(_DWORD *)(v5 + 8));
      *(_DWORD *)(v5 + 8) = result;
    }
  }
  else
  {
    v7 = *(_DWORD *)(this + 4);
    if ( !v7 || (v8 = (int)&result[-v7] >> 3, a3 >= v8) )
      v8 = a3;
    if ( v7 )
      v9 = (int)&result[-v7] >> 3;
    else
      v9 = 0;
    v10 = v8 + v9;
    v34 = v10;
    if ( v10 < 0 )
      v10 = 0;
    v35 = sub_620460E0(8 * v10);
    v11 = (_DWORD *)v35;
    for ( m = *(char **)(v5 + 4); m != a2; v11 += 2 )
    {
      if ( v11 )
      {
        *v11 = *(_DWORD *)m;
        v11[1] = *((_DWORD *)m + 1);
      }
      m += 8;
    }
    v13 = v11;
    if ( a3 )
    {
      v14 = a3;
      do
      {
        if ( v13 )
        {
          *v13 = *a4;
          v13[1] = a4[1];
          v5 = this;
        }
        v13 += 2;
        --v14;
      }
      while ( v14 );
    }
    v15 = *(char **)(v5 + 8);
    v16 = &v11[2 * a3];
    if ( a2 != v15 )
    {
      v17 = a2;
      do
      {
        if ( v16 )
        {
          *v16 = *(_DWORD *)v17;
          v16[1] = *((_DWORD *)v17 + 1);
        }
        v17 += 8;
        v16 += 2;
      }
      while ( v17 != v15 );
    }
    sub_62046130(*(LPVOID *)(this + 4));
    *(_DWORD *)(this + 12) = v35 + 8 * v34;
    v18 = *(_DWORD *)(this + 4);
    if ( v18 )
    {
      v19 = *(_DWORD *)(this + 8);
      *(_DWORD *)(this + 4) = v35;
      result = (char *)(v35 + 8 * (a3 + ((v19 - v18) >> 3)));
    }
    else
    {
      *(_DWORD *)(this + 4) = v35;
      result = (char *)(v35 + 8 * a3);
    }
    *(_DWORD *)(this + 8) = result;
  }
  return result;
}

/* ===== sub_62045540 ===== */
/* 62045540..62045578  56 B */
_DWORD *__thiscall sub_62045540(_DWORD *this, _DWORD *a2, int *a3)
{
  int *v3; // edx
  _DWORD *result; // eax
  int *v5; // edi
  _DWORD *v6; // esi
  int v7; // ebx

  v3 = a3;
  result = a2;
  v5 = (int *)this[2];
  v6 = a2;
  if ( a3 != v5 )
  {
    do
    {
      v7 = *v3;
      v3 += 2;
      *v6 = v7;
      v6[1] = *(v3 - 1);
      v6 += 2;
    }
    while ( v3 != v5 );
  }
  this[2] = v6;
  return result;
}

/* ===== sub_62045580 ===== */
/* 62045580..62045593  19 B */
int __thiscall sub_62045580(_DWORD *this)
{
  int v1; // edx

  v1 = this[1];
  if ( v1 )
    return (this[2] - v1) >> 3;
  else
    return 0;
}

/* ===== nullsub_1 ===== */
/* 620455A0..620455A3  3 B */
void __stdcall nullsub_1(int a1, int a2)
{
  ;
}

/* ===== sub_620455B0 ===== */
/* 620455B0..620456C7  279 B */
int __thiscall sub_620455B0(int this, unsigned int a2, unsigned int a3)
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
        if ( (unsigned __int8)sub_620456F0(v7, 1) )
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
          std::string::_Tidy((_DWORD *)this, 0);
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
    sub_62045AA0(*(_DWORD *)(this + 8) - v8);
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
/* 620456D0..620456E1  17 B */
int __thiscall std::string::_Eos(_DWORD *this, int a2)
{
  int result; // eax

  result = a2;
  this[2] = a2;
  *(_BYTE *)(this[1] + a2) = 0;
  return result;
}

/* ===== sub_620456F0 ===== */
/* 620456F0..6204580A  282 B */
char __thiscall sub_620456F0(_DWORD *this, unsigned int a2, char a3)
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
      sub_62045AA0(a2);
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
        sub_62045AA0(a2);
        return 1;
      }
      sub_62046130(v10);
    }
    this[1] = 0;
    this[2] = 0;
    this[3] = 0;
    sub_62045AA0(a2);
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
      sub_62046130(v7);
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

/* ===== sub_62045810 ===== */
/* 62045810..62045A53  579 B */
char *__thiscall sub_62045810(int this, char *a2, unsigned int a3, _DWORD *a4)
{
  int v5; // edi
  char *result; // eax
  int v7; // edx
  unsigned int v8; // ecx
  int v9; // eax
  int v10; // eax
  _DWORD *v11; // ecx
  char *m; // eax
  _DWORD *v13; // eax
  unsigned int v14; // edx
  char *v15; // edi
  _DWORD *v16; // edx
  char *v17; // eax
  int v18; // ecx
  int v19; // eax
  int v20; // ebx
  char *v21; // edx
  char *v22; // ecx
  char *v23; // eax
  unsigned int j; // ebp
  char *v25; // ecx
  char *k; // eax
  int v27; // ebp
  _DWORD *v28; // edx
  char *i; // ecx
  _DWORD *v30; // ecx
  char *v31; // eax
  int v32; // edx
  int v34; // [esp+14h] [ebp-4h]
  int v35; // [esp+20h] [ebp+8h]

  v5 = this;
  result = *(char **)(this + 8);
  if ( (*(_DWORD *)(this + 12) - (int)result) >> 3 >= a3 )
  {
    if ( (result - a2) >> 3 >= a3 )
    {
      if ( a3 )
      {
        v27 = 8 * a3;
        v28 = *(_DWORD **)(this + 8);
        for ( i = &result[-8 * a3]; i != result; v28 += 2 )
        {
          if ( v28 )
          {
            *v28 = *(_DWORD *)i;
            v28[1] = *((_DWORD *)i + 1);
          }
          i += 8;
        }
        v30 = *(_DWORD **)(v5 + 8);
        v31 = (char *)&v30[v27 / 0xFFFFFFFC];
        if ( a2 != (char *)&v30[v27 / 0xFFFFFFFC] )
        {
          do
          {
            v32 = *((_DWORD *)v31 - 2);
            v31 -= 8;
            v30 -= 2;
            *v30 = v32;
            v30[1] = *((_DWORD *)v31 + 1);
          }
          while ( v31 != a2 );
        }
        for ( result = a2; result != &a2[v27]; result += 8 )
        {
          *(_DWORD *)result = *a4;
          *((_DWORD *)result + 1) = a4[1];
        }
        *(_DWORD *)(v5 + 8) += v27;
      }
    }
    else
    {
      v20 = 8 * a3;
      v21 = &a2[8 * a3];
      if ( a2 != result )
      {
        v22 = &v21[-v20];
        do
        {
          if ( v21 )
          {
            *(_DWORD *)v21 = *(_DWORD *)v22;
            *((_DWORD *)v21 + 1) = *((_DWORD *)v22 + 1);
            v5 = this;
          }
          v22 += 8;
          v21 += 8;
        }
        while ( v22 != result );
      }
      v23 = *(char **)(v5 + 8);
      for ( j = a3 - ((v23 - a2) >> 3); j; --j )
      {
        if ( v23 )
        {
          *(_DWORD *)v23 = *a4;
          *((_DWORD *)v23 + 1) = a4[1];
        }
        v23 += 8;
      }
      v25 = *(char **)(v5 + 8);
      for ( k = a2; k != v25; k += 8 )
      {
        *(_DWORD *)k = *a4;
        *((_DWORD *)k + 1) = a4[1];
      }
      result = (char *)(v20 + *(_DWORD *)(v5 + 8));
      *(_DWORD *)(v5 + 8) = result;
    }
  }
  else
  {
    v7 = *(_DWORD *)(this + 4);
    if ( !v7 || (v8 = (int)&result[-v7] >> 3, a3 >= v8) )
      v8 = a3;
    if ( v7 )
      v9 = (int)&result[-v7] >> 3;
    else
      v9 = 0;
    v10 = v8 + v9;
    v34 = v10;
    if ( v10 < 0 )
      v10 = 0;
    v35 = sub_620460E0(8 * v10);
    v11 = (_DWORD *)v35;
    for ( m = *(char **)(v5 + 4); m != a2; v11 += 2 )
    {
      if ( v11 )
      {
        *v11 = *(_DWORD *)m;
        v11[1] = *((_DWORD *)m + 1);
      }
      m += 8;
    }
    v13 = v11;
    if ( a3 )
    {
      v14 = a3;
      do
      {
        if ( v13 )
        {
          *v13 = *a4;
          v13[1] = a4[1];
          v5 = this;
        }
        v13 += 2;
        --v14;
      }
      while ( v14 );
    }
    v15 = *(char **)(v5 + 8);
    v16 = &v11[2 * a3];
    if ( a2 != v15 )
    {
      v17 = a2;
      do
      {
        if ( v16 )
        {
          *v16 = *(_DWORD *)v17;
          v16[1] = *((_DWORD *)v17 + 1);
        }
        v17 += 8;
        v16 += 2;
      }
      while ( v17 != v15 );
    }
    sub_62046130(*(LPVOID *)(this + 4));
    *(_DWORD *)(this + 12) = v35 + 8 * v34;
    v18 = *(_DWORD *)(this + 4);
    if ( v18 )
    {
      v19 = *(_DWORD *)(this + 8);
      *(_DWORD *)(this + 4) = v35;
      result = (char *)(v35 + 8 * (a3 + ((v19 - v18) >> 3)));
    }
    else
    {
      *(_DWORD *)(this + 4) = v35;
      result = (char *)(v35 + 8 * a3);
    }
    *(_DWORD *)(this + 8) = result;
  }
  return result;
}

/* ===== sub_62045A60 ===== */
/* 62045A60..62045A94  52 B */
_DWORD *__stdcall sub_62045A60(_DWORD *a1, _DWORD *a2, _DWORD *a3)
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

/* ===== sub_62045AA0 ===== */
/* 62045AA0..62045BA8  264 B */
_BYTE *__thiscall sub_62045AA0(int this, unsigned int a2)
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
  v16 = (_BYTE *)sub_620460E0(v4);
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
      sub_62046130(v8);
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

/* ===== ?_Split@?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@std@@AAEXXZ ===== */
/* 62045BB0..62045C79  201 B */
void __thiscall std::string::_Split(int this)
{
  const char *v2; // ecx
  char v3; // al
  const char *v4; // esi
  unsigned int v5; // kr04_4
  unsigned int v6; // ebx
  int v7; // ecx
  char v8; // al
  unsigned int v9; // eax
  int v10; // ecx

  v2 = *(const char **)(this + 4);
  if ( v2 )
  {
    v3 = *(v2 - 1);
    if ( v3 )
    {
      if ( v3 != -1 )
      {
        v4 = v2;
        *((_BYTE *)v2 - 1) = v3 - 1;
        *(_DWORD *)(this + 4) = 0;
        *(_DWORD *)(this + 8) = 0;
        *(_DWORD *)(this + 12) = 0;
        v5 = strlen(v2) + 1;
        v6 = v5 - 1;
        if ( v5 - 1 > 0xFFFFFFFD )
          std::_Xlen();
        v7 = *(_DWORD *)(this + 4);
        if ( v7 && (v8 = *(_BYTE *)(v7 - 1)) != 0 && v8 != -1 )
        {
          if ( v5 == 1 )
          {
            *(_BYTE *)(v7 - 1) = v8 - 1;
            std::string::_Tidy((_DWORD *)this, 0);
            return;
          }
        }
        else
        {
          if ( v5 == 1 )
          {
            std::string::_Tidy((_DWORD *)this, 1);
            return;
          }
          v9 = *(_DWORD *)(this + 12);
          if ( v9 <= 0x1F && v9 >= v6 )
            goto LABEL_17;
          std::string::_Tidy((_DWORD *)this, 1);
        }
        sub_62045AA0(this, v6);
LABEL_17:
        qmemcpy(*(void **)(this + 4), v4, v6);
        v10 = *(_DWORD *)(this + 4);
        *(_DWORD *)(this + 8) = v6;
        *(_BYTE *)(v6 + v10) = 0;
      }
    }
  }
}

/* ===== sub_62045C80 ===== */
/* 62045C80..62045CAB  43 B */
_DWORD *__stdcall sub_62045C80(_DWORD *a1, _DWORD *a2, _DWORD *a3)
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

/* ===== sub_62045CB0 ===== */
/* 62045CB0..62045D1F  111 B */
void *__thiscall sub_62045CB0(void *this)
{
  char *v2; // eax
  char *v3; // eax

  if ( !InterlockedIncrement(&Addend) )
  {
    InterlockedIncrement(&Addend);
    v2 = (char *)sub_620460E0(0x60u);
    if ( v2 )
      v3 = sub_62042F90(v2);
    else
      v3 = 0;
    ArgList = v3;
  }
  return this;
}

/* ===== sub_62045D60 ===== */
/* 62045D60..62045D77  23 B */
_DWORD *__cdecl sub_62045D60(_DWORD *a1, _DWORD *a2)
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

/* ===== sub_62045D80 ===== */
/* 62045D80..62045E49  201 B */
_DWORD *__cdecl sub_62045D80(_DWORD *a1, int a2, int a3, unsigned int *a4)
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

/* ===== unknown_libname_1 ===== */
/* 62045E50..62045E7C  44 B */
// Microsoft VisualC 2-14/net runtime
int unknown_libname_1()
{
  if ( (byte_6205BB50 & 1) == 0 )
    byte_6205BB50 |= 1u;
  return atexit(nullsub_3);
}

/* ===== nullsub_3 ===== */
/* 62045E80..62045E81  1 B */
void __cdecl nullsub_3()
{
  ;
}

/* ===== sub_62045E90 ===== */
/* 62045E90..62045EA6  22 B */
_DWORD *__thiscall sub_62045E90(_DWORD *this, _DWORD *a2, _DWORD *a3)
{
  _DWORD *result; // eax

  result = this;
  *this = *a2;
  this[1] = *a3;
  return result;
}

/* ===== sub_62045EB0 ===== */
/* 62045EB0..62045ECB  27 B */
int __cdecl sub_62045EB0(char *a1)
{
  int result; // eax

  if ( a1 )
  {
    sub_620418A0(a1);
    return sub_62046130(a1);
  }
  return result;
}

/* ===== sub_62045ED0 ===== */
/* 62045ED0..62045F11  65 B */
int __cdecl sub_62045ED0(int a1, int a2, _DWORD *a3)
{
  int v3; // esi
  int v4; // ecx
  int v5; // eax

  v3 = a1;
  v4 = (a2 - a1) >> 3;
  if ( v4 <= 0 )
    return a1;
  do
  {
    v5 = v4 / 2;
    if ( *(_DWORD *)(v3 + 8 * (v4 / 2)) >= *a3 )
    {
      v4 /= 2;
    }
    else
    {
      v3 += 8 * v5 + 8;
      v4 += -1 - v5;
    }
  }
  while ( v4 > 0 );
  return v3;
}

/* ===== sub_62045F20 ===== */
/* 62045F20..62045F61  65 B */
int __cdecl sub_62045F20(int a1, int a2, _DWORD *a3)
{
  int v3; // esi
  int v4; // ecx
  int v5; // eax

  v3 = a1;
  v4 = (a2 - a1) >> 3;
  if ( v4 <= 0 )
    return a1;
  do
  {
    v5 = v4 / 2;
    if ( *a3 < *(_DWORD *)(v3 + 8 * (v4 / 2)) )
    {
      v4 /= 2;
    }
    else
    {
      v3 += 8 * v5 + 8;
      v4 += -1 - v5;
    }
  }
  while ( v4 > 0 );
  return v3;
}

/* ===== sub_62045F70 ===== */
/* 62045F70..62045F7A  10 B */
void sub_62045F70()
{
  sub_62045F80();
  JUMPOUT(0x62045F90);
}

/* ===== sub_62045F80 ===== */
/* 62045F80..620460D9  345 B */
int *sub_62045F80()
{
  char *v0; // eax
  char *v1; // edx
  char *v2; // eax
  char *v3; // ecx
  char *v4; // eax
  char *v5; // ecx

  dword_6205B770[0] = (int)&off_62053228;
  InitializeCriticalSection((LPCRITICAL_SECTION)&dword_6205B770[1]);
  v0 = (char *)malloc(0x800u);
  v1 = v0 + 2016;
  dword_6205B770[7] = (int)v0;
  dword_6205B770[8] = (int)v0;
  do
  {
    *((_DWORD *)v0 + 7) = v0 + 32;
    v0 += 32;
  }
  while ( v0 != v1 );
  *((_DWORD *)v0 + 7) = 0;
  dword_6205B794[0] = (int)&off_6205322C;
  InitializeCriticalSection((LPCRITICAL_SECTION)&dword_6205B794[1]);
  v2 = (char *)malloc(0x1000u);
  v3 = v2 + 3968;
  dword_6205B794[7] = (int)v2;
  dword_6205B794[8] = (int)v2;
  do
  {
    *((_DWORD *)v2 + 31) = v2 + 128;
    v2 += 128;
  }
  while ( v2 != v3 );
  *((_DWORD *)v2 + 31) = 0;
  dword_6205B7B8[0] = (int)&off_62053230;
  InitializeCriticalSection((LPCRITICAL_SECTION)&dword_6205B7B8[1]);
  v4 = (char *)malloc(0x4000u);
  v5 = v4 + 15872;
  dword_6205B7B8[7] = (int)v4;
  dword_6205B7B8[8] = (int)v4;
  do
  {
    *((_DWORD *)v4 + 127) = v4 + 512;
    v4 += 512;
  }
  while ( v4 != v5 );
  *((_DWORD *)v4 + 127) = 0;
  return dword_6205B770;
}

/* ===== sub_620460E0 ===== */
/* 620460E0..6204612E  78 B */
void *__cdecl sub_620460E0(size_t Size)
{
  void *result; // eax

  if ( Size <= 0x20 )
  {
    result = (void *)sub_620461A0(Size);
    goto LABEL_7;
  }
  if ( Size <= 0x80 )
  {
    result = (void *)sub_620462A0(Size);
    goto LABEL_7;
  }
  if ( Size <= 0x200 )
  {
    result = (void *)sub_62046460(Size);
LABEL_7:
    if ( result )
      return result;
  }
  return malloc(Size);
}

/* ===== sub_62046130 ===== */
/* 62046130..62046171  65 B */
void __cdecl sub_62046130(LPVOID lpMem)
{
  if ( lpMem && sub_620461E0(lpMem) && sub_62046310(lpMem) )
  {
    if ( sub_62046510(lpMem) )
      sub_62047567(lpMem);
  }
}

/* ===== _DllMain@12 ===== */
/* 62046180..6204619A  26 B */
BOOL __stdcall DllMain(HINSTANCE hinstDLL, DWORD fdwReason, LPVOID lpvReserved)
{
  if ( fdwReason == 1 )
    OutputDebugStringA(OutputString);
  return 1;
}

/* ===== sub_620461A0 ===== */
/* 620461A0..620461DD  61 B */
int __thiscall sub_620461A0(int this, unsigned int a2)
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

/* ===== sub_620461E0 ===== */
/* 620461E0..62046232  82 B */
int __thiscall sub_620461E0(int this, unsigned int a2)
{
  unsigned int v3; // ecx
  div_t v4; // rax

  v3 = *(_DWORD *)(this + 28);
  if ( a2 < v3 )
    return -1;
  v4 = div(a2 - v3, 32);
  if ( v4.rem || v4.quot >= 64 )
    return -1;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  *(_DWORD *)(a2 + 28) = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = a2;
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return 0;
}

/* ===== ?Init@CMusic@@QAEHPAUHWND__@@KK@Z ===== */
/* 62046240..62046257  23 B */
BOOL __thiscall CMusic::Init(CMusic *this, HWND a2, unsigned int a3, void *a4)
{
  return CDS::Init(this, a2, a3, a4);
}

/* ===== ?OpenWave@CMusic@@QBEPAXPBDK@Z ===== */
/* 62046260..62046272  18 B */
void *__thiscall CMusic::OpenWave(CMusic *this, char *a2, unsigned int a3)
{
  return CDS::OpenWave(this, a2, a3);
}

/* ===== ?PlayWave@CMusic@@QBEHPAXKK@Z ===== */
/* 62046280..62046297  23 B */
BOOL __thiscall CMusic::PlayWave(CMusic *this, void *a2, unsigned int a3, unsigned int a4)
{
  return CDS::PlayWave(this, a2, a3, a4);
}

/* ===== sub_620462A0 ===== */
/* 620462A0..620462DF  63 B */
int __thiscall sub_620462A0(int this, unsigned int a2)
{
  int v3; // ebx

  if ( a2 > 0x80 || !*(_DWORD *)(this + 32) )
    return 0;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  v3 = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = *(_DWORD *)(v3 + 124);
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return v3;
}

/* ===== ?PauseWave@CMusic@@QBEHPAX@Z ===== */
/* 620462E0..620462ED  13 B */
BOOL __thiscall CMusic::PauseWave(CMusic *this, void *a2)
{
  return CDS::PauseWave(this, a2);
}

/* ===== ?StopWave@CMusic@@QBEHPAX@Z ===== */
/* 620462F0..620462FD  13 B */
BOOL __thiscall CMusic::StopWave(CMusic *this, void *a2)
{
  return CDS::StopWave(this, a2);
}

/* ===== ?CloseWave@CMusic@@QBEHPAX@Z ===== */
/* 62046300..6204630D  13 B */
BOOL __thiscall CMusic::CloseWave(CMusic *this, void *a2)
{
  return CDS::CloseWave(this, a2);
}

/* ===== sub_62046310 ===== */
/* 62046310..62046365  85 B */
int __thiscall sub_62046310(int this, unsigned int a2)
{
  unsigned int v3; // ecx
  div_t v4; // rax

  v3 = *(_DWORD *)(this + 28);
  if ( a2 < v3 )
    return -1;
  v4 = div(a2 - v3, 128);
  if ( v4.rem || v4.quot >= 32 )
    return -1;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  *(_DWORD *)(a2 + 124) = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = a2;
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return 0;
}

/* ===== ?CopyWave@CMusic@@QBEPAXPAX@Z ===== */
/* 62046370..6204637D  13 B */
void *__thiscall CMusic::CopyWave(CMusic *this, void *a2)
{
  return CDS::CopyWave(this, a2);
}

/* ===== ?IsPlaying@CMusic@@QBEHPAX@Z ===== */
/* 62046380..6204638D  13 B */
int __thiscall CMusic::IsPlaying(CMusic *this, void *a2)
{
  return CDS::IsPlaying(this, a2);
}

/* ===== ?SetFadeOut@CMusic@@QBEHPAXK@Z ===== */
/* 62046390..620463A2  18 B */
BOOL __thiscall CMusic::SetFadeOut(CMusic *this, void *a2, unsigned int a3)
{
  return CDS::SetFadeOut(this, a2, a3);
}

/* ===== ?SetVolume@CMusic@@QBEHPAXJHK@Z ===== */
/* 620463B0..620463CC  28 B */
BOOL __thiscall CMusic::SetVolume(CMusic *this, void *a2, int a3, int a4, unsigned int a5)
{
  return CDS::SetVolume(this, a2, a3, a4, a5);
}

/* ===== ?GetBufferParams@CMusic@@QBEHPAXPAU_DS3DBUFFER@@@Z ===== */
/* 620463D0..620463E2  18 B */
BOOL __thiscall CMusic::GetBufferParams(CMusic *this, void *a2, struct _DS3DBUFFER *a3)
{
  return CDS::GetBufferParams(this, a2, a3);
}

/* ===== ?SetBufferParams@CMusic@@QBEHPAXPAU_DS3DBUFFER@@K@Z ===== */
/* 620463F0..62046407  23 B */
BOOL __thiscall CMusic::SetBufferParams(CMusic *this, void *a2, struct _DS3DBUFFER *a3, unsigned int a4)
{
  return CDS::SetBufferParams(this, a2, a3, a4);
}

/* ===== ?GetListnerParams@CMusic@@QBEHPAU_DS3DLISTENER@@@Z ===== */
/* 62046410..6204641D  13 B */
BOOL __thiscall CMusic::GetListnerParams(CMusic *this, struct _DS3DLISTENER *a2)
{
  return CDS::GetListenerParams(this, a2);
}

/* ===== ?SetListnerParams@CMusic@@QBEHPAU_DS3DLISTENER@@K@Z ===== */
/* 62046420..62046432  18 B */
BOOL __thiscall CMusic::SetListnerParams(CMusic *this, struct _DS3DLISTENER *a2, unsigned int a3)
{
  return CDS::SetListenerParams(this, a2, a3);
}

/* ===== ?CommitDeferredSettings@CMusic@@QBEHXZ ===== */
/* 62046440..62046445  5 B */
// attributes: thunk
BOOL __thiscall CMusic::CommitDeferredSettings(CDS *this)
{
  return CDS::CommitDeferredSettings(this);
}

/* ===== ?GetDefaultFrequency@CMusic@@QBEKXZ ===== */
/* 62046450..62046455  5 B */
// attributes: thunk
BOOL __thiscall CMusic::GetDefaultFrequency(CDS *this)
{
  return CDS::GetDefaultFrequency(this);
}

/* ===== sub_62046460 ===== */
/* 62046460..620464A2  66 B */
int __thiscall sub_62046460(int this, unsigned int a2)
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

/* ===== ?GetFrequency@CMusic@@QBEHPAXPAK@Z ===== */
/* 620464B0..620464C2  18 B */
BOOL __thiscall CMusic::GetFrequency(CMusic *this, void *a2, unsigned int *a3)
{
  return CDS::GetFrequency(this, a2, a3);
}

/* ===== ?SetFrequency@CMusic@@QBEHPAXK@Z ===== */
/* 620464D0..620464E2  18 B */
BOOL __thiscall CMusic::SetFrequency(CMusic *this, void *a2, unsigned int a3)
{
  return CDS::SetFrequency(this, a2, a3);
}

/* ===== ?GetLastError@CMusic@@QBEKXZ ===== */
/* 620464F0..620464F4  4 B */
unsigned int __thiscall CMusic::GetLastError(CMusic *this)
{
  return *((_DWORD *)this + 1);
}

/* ===== ??0CMusic@@QAE@XZ ===== */
/* 62046500..6204650C  12 B */
CMusic *__thiscall CMusic::CMusic(CMusic *this)
{
  CDS::CDS(this);
  return this;
}

/* ===== sub_62046510 ===== */
/* 62046510..62046568  88 B */
int __thiscall sub_62046510(int this, unsigned int a2)
{
  unsigned int v3; // ecx
  div_t v4; // rax

  v3 = *(_DWORD *)(this + 28);
  if ( a2 < v3 )
    return -1;
  v4 = div(a2 - v3, 512);
  if ( v4.rem || v4.quot >= 32 )
    return -1;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  *(_DWORD *)(a2 + 508) = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = a2;
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return 0;
}

/* ===== ??0CMusic@@QAE@ABV0@@Z ===== */
/* 62046570..62046583  19 B */
CMusic *__thiscall CMusic::CMusic(CMusic *this, const struct CMusic *a2)
{
  CDS::CDS(this, a2);
  return this;
}

/* ===== ??4CMusic@@QAEAAV0@ABV0@@Z ===== */
/* 62046590..6204659F  15 B */
_DWORD *__thiscall CMusic::operator=(_DWORD *this, int a2)
{
  _DWORD *result; // eax

  result = this;
  this[1] = *(_DWORD *)(a2 + 4);
  return result;
}

/* ===== ??1CMusic@@QAE@XZ ===== */
/* 620465A0..620465A5  5 B */
// attributes: thunk
void __thiscall CMusic::~CMusic(void **this)
{
  CDS::~CDS(this);
}

/* ===== CreateEventA ===== */
/* 62046670..62046676  6 B */
// attributes: thunk
HANDLE __stdcall CreateEventA(
        LPSECURITY_ATTRIBUTES lpEventAttributes,
        BOOL bManualReset,
        BOOL bInitialState,
        LPCSTR lpName)
{
  return __imp_CreateEventA(lpEventAttributes, bManualReset, bInitialState, lpName);
}

/* ===== InterlockedDecrement ===== */
/* 62046676..6204667C  6 B */
// attributes: thunk
LONG __stdcall InterlockedDecrement(volatile LONG *lpAddend)
{
  return __imp_InterlockedDecrement(lpAddend);
}

/* ===== InterlockedIncrement ===== */
/* 6204667C..62046682  6 B */
// attributes: thunk
LONG __stdcall InterlockedIncrement(volatile LONG *lpAddend)
{
  return __imp_InterlockedIncrement(lpAddend);
}

/* ===== CloseHandle ===== */
/* 62046682..62046688  6 B */
// attributes: thunk
BOOL __stdcall CloseHandle(HANDLE hObject)
{
  return __imp_CloseHandle(hObject);
}

/* ===== WaitForMultipleObjects ===== */
/* 62046688..6204668E  6 B */
// attributes: thunk
DWORD __stdcall WaitForMultipleObjects(DWORD nCount, const HANDLE *lpHandles, BOOL bWaitAll, DWORD dwMilliseconds)
{
  return __imp_WaitForMultipleObjects(nCount, lpHandles, bWaitAll, dwMilliseconds);
}

/* ===== WaitForSingleObject ===== */
/* 6204668E..62046694  6 B */
// attributes: thunk
DWORD __stdcall WaitForSingleObject(HANDLE hHandle, DWORD dwMilliseconds)
{
  return __imp_WaitForSingleObject(hHandle, dwMilliseconds);
}

/* ===== InitializeCriticalSection ===== */
/* 62046694..6204669A  6 B */
// attributes: thunk
void __stdcall InitializeCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
{
  __imp_InitializeCriticalSection(lpCriticalSection);
}

/* ===== DeleteCriticalSection ===== */
/* 6204669A..620466A0  6 B */
// attributes: thunk
void __stdcall DeleteCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
{
  __imp_DeleteCriticalSection(lpCriticalSection);
}

/* ===== LeaveCriticalSection ===== */
/* 620466A0..620466A6  6 B */
// attributes: thunk
void __stdcall LeaveCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
{
  __imp_LeaveCriticalSection(lpCriticalSection);
}

/* ===== EnterCriticalSection ===== */
/* 620466A6..620466AC  6 B */
// attributes: thunk
void __stdcall EnterCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
{
  __imp_EnterCriticalSection(lpCriticalSection);
}

/* ===== SetEvent ===== */
/* 620466AC..620466B2  6 B */
// attributes: thunk
BOOL __stdcall SetEvent(HANDLE hEvent)
{
  return __imp_SetEvent(hEvent);
}

/* ===== OutputDebugStringA ===== */
/* 620466B2..620466B8  6 B */
// attributes: thunk
void __stdcall OutputDebugStringA(LPCSTR lpOutputString)
{
  __imp_OutputDebugStringA(lpOutputString);
}

/* ===== PostMessageA ===== */
/* 620466B8..620466BE  6 B */
// attributes: thunk
BOOL __stdcall PostMessageA(HWND hWnd, UINT Msg, WPARAM wParam, LPARAM lParam)
{
  return __imp_PostMessageA(hWnd, Msg, wParam, lParam);
}

/* ===== ??1CMem@@UAE@XZ ===== */
/* 620466BE..620466C4  6 B */
// attributes: thunk
void __thiscall CMem::~CMem(CMem *this)
{
  __imp_??1CMem@@UAE@XZ(this);
}

/* ===== ??0CMem@@QAE@XZ ===== */
/* 620466C4..620466CA  6 B */
// attributes: thunk
CMem *__thiscall CMem::CMem(CMem *this)
{
  return __imp_??0CMem@@QAE@XZ(this);
}

/* ===== ?Alloc@CMem@@QAEPAXI@Z ===== */
/* 620466CA..620466D0  6 B */
// attributes: thunk
void *__thiscall CMem::Alloc(CMem *this, unsigned int a2)
{
  return __imp_?Alloc@CMem@@QAEPAXI@Z(this, a2);
}

/* ===== ??1CMMTimer@@QAE@XZ ===== */
/* 620466D0..620466D6  6 B */
// attributes: thunk
void __thiscall CMMTimer::~CMMTimer(CMMTimer *this)
{
  __imp_??1CMMTimer@@QAE@XZ(this);
}

/* ===== ??1CTimeCounter@@QAE@XZ ===== */
/* 620466D6..620466DC  6 B */
// attributes: thunk
void __thiscall CTimeCounter::~CTimeCounter(CTimeCounter *this)
{
  __imp_??1CTimeCounter@@QAE@XZ(this);
}

/* ===== ?InstallIPFProc@@YAHXZ ===== */
/* 620466DC..620466E2  6 B */
// attributes: thunk
int __cdecl InstallIPFProc()
{
  return __imp_?InstallIPFProc@@YAHXZ();
}

/* ===== ??0CMMTimer@@QAE@XZ ===== */
/* 620466E2..620466E8  6 B */
// attributes: thunk
CMMTimer *__thiscall CMMTimer::CMMTimer(CMMTimer *this)
{
  return __imp_??0CMMTimer@@QAE@XZ(this);
}

/* ===== ??0CTimeCounter@@QAE@W4CTIMECOUNTER_TYPE@@@Z ===== */
/* 620466E8..620466EE  6 B */
// attributes: thunk
int __thiscall CTimeCounter::CTimeCounter(void *this, int a2)
{
  return __imp_??0CTimeCounter@@QAE@W4CTIMECOUNTER_TYPE@@@Z(this, a2);
}

/* ===== ?UnInstallIPFProc@@YAXXZ ===== */
/* 620466EE..620466F4  6 B */
// attributes: thunk
void __cdecl UnInstallIPFProc()
{
  __imp_?UnInstallIPFProc@@YAXXZ();
}

/* ===== ?DeleteTimerEvent@CMMTimer@@QAEHPAX@Z ===== */
/* 620466F4..620466FA  6 B */
// attributes: thunk
int __thiscall CMMTimer::DeleteTimerEvent(CMMTimer *this, void *a2)
{
  return __imp_?DeleteTimerEvent@CMMTimer@@QAEHPAX@Z(this, a2);
}

/* ===== ?SetTimerEvent@CMMTimer@@QAEPAXKH@Z ===== */
/* 620466FA..62046700  6 B */
// attributes: thunk
void *__thiscall CMMTimer::SetTimerEvent(CMMTimer *this, unsigned int a2, int a3)
{
  return __imp_?SetTimerEvent@CMMTimer@@QAEPAXKH@Z(this, a2, a3);
}

/* ===== ?GetEventHandle@CMMTimer@@QAEPAXPAX@Z ===== */
/* 62046700..62046706  6 B */
// attributes: thunk
void *__thiscall CMMTimer::GetEventHandle(CMMTimer *this, void *a2)
{
  return __imp_?GetEventHandle@CMMTimer@@QAEPAXPAX@Z(this, a2);
}

/* ===== ?_Xlen@std@@YAXXZ ===== */
/* 62046706..62046760  90 B */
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
  std::string::assign((void *)"string too long", v1);
  v5 = 0;
  sub_62046760(v3);
  pExceptionObject = &std::length_error::`vftable';
  _CxxThrowException(&pExceptionObject, (_ThrowInfo *)&_TI3_AVlength_error_std__);
}

/* ===== sub_62046760 ===== */
/* 62046760..620467C4  100 B */
exception *__thiscall sub_62046760(exception *this, _BYTE *a2)
{
  char *v4[4]; // [esp+10h] [ebp-10h] BYREF

  v4[0] = (char *)&dword_62055524;
  exception::exception(this, (const char *const *)v4);
  v4[3] = 0;
  *((_BYTE *)this + 12) = *a2;
  std::string::_Tidy((_DWORD *)this + 3, 0);
  std::string::assign(a2, 0, -1);
  *(_DWORD *)this = &std::logic_error::`vftable';
  return this;
}

/* ===== sub_620467C4 ===== */
/* 620467C4..620467D1  13 B */
// ?what@runtime_error@@UBEPBDXZ
// doubtful name
int *__thiscall sub_620467C4(_DWORD *this)
{
  int *result; // eax

  result = (int *)this[4];
  if ( !result )
    return &dword_62053214;
  return result;
}

/* ===== sub_620467D1 ===== */
/* 620467D1..620467EE  29 B */
void __thiscall __noreturn sub_620467D1(struct exception *this)
{
  _BYTE pExceptionObject[28]; // [esp+0h] [ebp-1Ch] BYREF

  sub_62046847(this);
  _CxxThrowException(pExceptionObject, (_ThrowInfo *)&_TI2_AVlogic_error_std__);
}

/* ===== unknown_libname_2 ===== */
/* 620467EE..6204682B  61 B */
// Microsoft VisualC 2-14/net runtime
int __thiscall unknown_libname_2(_DWORD *this)
{
  *this = &std::logic_error::`vftable';
  std::string::_Tidy(this + 3, 1);
  return sub_62047A2B(this);
}

/* ===== sub_6204682B ===== */
/* 6204682B..62046847  28 B */
_DWORD *__thiscall sub_6204682B(_DWORD *this, char a2)
{
  unknown_libname_2(this);
  if ( (a2 & 1) != 0 )
    sub_62046130(this);
  return this;
}

/* ===== sub_62046847 ===== */
/* 62046847..620468A4  93 B */
exception *__thiscall sub_62046847(exception *this, struct exception *a2)
{
  exception::exception(this, a2);
  *((_BYTE *)this + 12) = *((_BYTE *)a2 + 12);
  std::string::_Tidy((_DWORD *)this + 3, 0);
  std::string::assign((char *)a2 + 12, 0, -1);
  *(_DWORD *)this = &std::logic_error::`vftable';
  return this;
}

/* ===== unknown_libname_3 ===== */
/* 620468A4..620468E1  61 B */
// Microsoft VisualC 2-14/net runtime
int __thiscall unknown_libname_3(_DWORD *this)
{
  *this = &std::logic_error::`vftable';
  std::string::_Tidy(this + 3, 1);
  return sub_62047A2B(this);
}

/* ===== sub_620468E1 ===== */
/* 620468E1..620468FE  29 B */
void __thiscall __noreturn sub_620468E1(struct exception *this)
{
  _BYTE pExceptionObject[28]; // [esp+0h] [ebp-1Ch] BYREF

  sub_6204691A(this);
  _CxxThrowException(pExceptionObject, (_ThrowInfo *)&_TI3_AVlength_error_std__);
}

/* ===== sub_620468FE ===== */
/* 620468FE..6204691A  28 B */
_DWORD *__thiscall sub_620468FE(_DWORD *this, char a2)
{
  unknown_libname_3(this);
  if ( (a2 & 1) != 0 )
    sub_62046130(this);
  return this;
}

/* ===== sub_6204691A ===== */
/* 6204691A..62046932  24 B */
exception *__thiscall sub_6204691A(exception *this, struct exception *a2)
{
  sub_62046847(this, a2);
  *(_DWORD *)this = &std::length_error::`vftable';
  return this;
}

/* ===== ?_Xran@std@@YAXXZ ===== */
/* 62046932..6204698C  90 B */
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
  std::string::assign((void *)"invalid string position", v0);
  v4 = 0;
  sub_62046760((exception *)pExceptionObject, v2);
  pExceptionObject[0] = &std::out_of_range::`vftable';
  _CxxThrowException(pExceptionObject, (_ThrowInfo *)&_TI3_AVout_of_range_std__);
}

/* ===== unknown_libname_4 ===== */
/* 6204698C..620469C9  61 B */
// Microsoft VisualC 2-14/net runtime
int __thiscall unknown_libname_4(_DWORD *this)
{
  *this = &std::logic_error::`vftable';
  std::string::_Tidy(this + 3, 1);
  return sub_62047A2B(this);
}

/* ===== sub_620469C9 ===== */
/* 620469C9..620469E6  29 B */
void __thiscall __noreturn sub_620469C9(struct exception *this)
{
  _BYTE pExceptionObject[28]; // [esp+0h] [ebp-1Ch] BYREF

  sub_62046A02(this);
  _CxxThrowException(pExceptionObject, (_ThrowInfo *)&_TI3_AVout_of_range_std__);
}

/* ===== sub_620469E6 ===== */
/* 620469E6..62046A02  28 B */
_DWORD *__thiscall sub_620469E6(_DWORD *this, char a2)
{
  unknown_libname_4(this);
  if ( (a2 & 1) != 0 )
    sub_62046130(this);
  return this;
}

/* ===== sub_62046A02 ===== */
/* 62046A02..62046A1A  24 B */
exception *__thiscall sub_62046A02(exception *this, struct exception *a2)
{
  sub_62046847(this, a2);
  *(_DWORD *)this = &std::out_of_range::`vftable';
  return this;
}

/* ===== ?assign@?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@std@@QAEAAV12@ABV12@II@Z ===== */
/* 62046A1A..62046AE8  206 B */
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
    sub_620455B0(this, a3 + v5, 0xFFFFFFFF);
    sub_620455B0(this, 0, a3);
  }
  else
  {
    if ( !v5 || v5 != a2[2] )
      goto LABEL_22;
    v6 = (int *)a2[1];
    if ( !v6 )
      v6 = &dword_62053214;
    if ( *((_BYTE *)v6 - 1) < 0xFEu )
    {
      std::string::_Tidy((_DWORD *)this, 1);
      v7 = (int *)a2[1];
      if ( !v7 )
        v7 = &dword_62053214;
      *(_DWORD *)(this + 4) = v7;
      *(_DWORD *)(this + 8) = a2[2];
      *(_DWORD *)(this + 12) = a2[3];
      ++*((_BYTE *)v7 - 1);
    }
    else
    {
LABEL_22:
      if ( sub_620456F0((_DWORD *)this, v5, 1) )
      {
        v8 = (int *)a2[1];
        if ( !v8 )
          v8 = &dword_62053214;
        memcpy_0(*(void **)(this + 4), (char *)v8 + a3, v5);
        v9 = *(_DWORD *)(this + 4);
        *(_DWORD *)(this + 8) = v5;
        *(_BYTE *)(v9 + v5) = 0;
      }
    }
  }
  return this;
}

/* ===== ?assign@?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@std@@QAEAAV12@PBDI@Z ===== */
/* 62046AE8..62046B1D  53 B */
int __thiscall std::string::assign(int this, void *Src, size_t Size)
{
  int v4; // eax

  if ( sub_620456F0((_DWORD *)this, Size, 1) )
  {
    memcpy_0(*(void **)(this + 4), Src, Size);
    v4 = *(_DWORD *)(this + 4);
    *(_DWORD *)(this + 8) = Size;
    *(_BYTE *)(v4 + Size) = 0;
  }
  return this;
}

/* ===== unknown_libname_5 ===== */
/* 62046B1D..62046B47  42 B */
// Microsoft VisualC 2-14/net runtime
int unknown_libname_5()
{
  if ( (byte_6205BB50 & 1) == 0 )
    byte_6205BB50 |= 1u;
  sub_62046B47();
  if ( (byte_6205BB51 & 1) == 0 )
    byte_6205BB51 |= 1u;
  return atexit(nullsub_4);
}

/* ===== sub_62046B47 ===== */
/* 62046B47..62046B53  12 B */
int sub_62046B47()
{
  return atexit(nullsub_3);
}

/* ===== nullsub_4 ===== */
/* 62046B5F..62046B60  1 B */
void __cdecl nullsub_4()
{
  ;
}

/* ===== acmStreamClose ===== */
/* 62046B60..62046B66  6 B */
// attributes: thunk
MMRESULT __stdcall acmStreamClose(HACMSTREAM has, DWORD fdwClose)
{
  return __imp_acmStreamClose(has, fdwClose);
}

/* ===== acmStreamPrepareHeader ===== */
/* 62046B66..62046B6C  6 B */
// attributes: thunk
MMRESULT __stdcall acmStreamPrepareHeader(HACMSTREAM has, LPACMSTREAMHEADER pash, DWORD fdwPrepare)
{
  return __imp_acmStreamPrepareHeader(has, pash, fdwPrepare);
}

/* ===== acmStreamSize ===== */
/* 62046B6C..62046B72  6 B */
// attributes: thunk
MMRESULT __stdcall acmStreamSize(HACMSTREAM has, DWORD cbInput, LPDWORD pdwOutputBytes, DWORD fdwSize)
{
  return __imp_acmStreamSize(has, cbInput, pdwOutputBytes, fdwSize);
}

/* ===== acmStreamOpen ===== */
/* 62046B72..62046B78  6 B */
// attributes: thunk
MMRESULT __stdcall acmStreamOpen(
        LPHACMSTREAM phas,
        HACMDRIVER had,
        LPWAVEFORMATEX pwfxSrc,
        LPWAVEFORMATEX pwfxDst,
        LPWAVEFILTER pwfltr,
        DWORD_PTR dwCallback,
        DWORD_PTR dwInstance,
        DWORD fdwOpen)
{
  return __imp_acmStreamOpen(phas, had, pwfxSrc, pwfxDst, pwfltr, dwCallback, dwInstance, fdwOpen);
}

/* ===== acmStreamUnprepareHeader ===== */
/* 62046B78..62046B7E  6 B */
// attributes: thunk
MMRESULT __stdcall acmStreamUnprepareHeader(HACMSTREAM has, LPACMSTREAMHEADER pash, DWORD fdwUnprepare)
{
  return __imp_acmStreamUnprepareHeader(has, pash, fdwUnprepare);
}

/* ===== acmStreamConvert ===== */
/* 62046B7E..62046B84  6 B */
// attributes: thunk
MMRESULT __stdcall acmStreamConvert(HACMSTREAM has, LPACMSTREAMHEADER pash, DWORD fdwConvert)
{
  return __imp_acmStreamConvert(has, pash, fdwConvert);
}

/* ===== DirectSoundCreate8 ===== */
/* 62046B84..62046B8A  6 B */
// attributes: thunk
HRESULT __stdcall DirectSoundCreate8(LPCGUID pcGuidDevice, LPDIRECTSOUND8 *ppDS8, LPUNKNOWN pUnkOuter)
{
  return __imp_DirectSoundCreate8(pcGuidDevice, ppDS8, pUnkOuter);
}

/* ===== mmioAscend ===== */
/* 62046B8A..62046B90  6 B */
// attributes: thunk
MMRESULT __stdcall mmioAscend(HMMIO hmmio, LPMMCKINFO pmmcki, UINT fuAscend)
{
  return __imp_mmioAscend(hmmio, pmmcki, fuAscend);
}

/* ===== mmioRead ===== */
/* 62046B90..62046B96  6 B */
// attributes: thunk
LONG __stdcall mmioRead(HMMIO hmmio, HPSTR pch, LONG cch)
{
  return __imp_mmioRead(hmmio, pch, cch);
}

/* ===== mmioClose ===== */
/* 62046B96..62046B9C  6 B */
// attributes: thunk
MMRESULT __stdcall mmioClose(HMMIO hmmio, UINT fuClose)
{
  return __imp_mmioClose(hmmio, fuClose);
}

/* ===== mmioDescend ===== */
/* 62046B9C..62046BA2  6 B */
// attributes: thunk
MMRESULT __stdcall mmioDescend(HMMIO hmmio, LPMMCKINFO pmmcki, const MMCKINFO *pmmckiParent, UINT fuDescend)
{
  return __imp_mmioDescend(hmmio, pmmcki, pmmckiParent, fuDescend);
}

/* ===== mmioSeek ===== */
/* 62046BA2..62046BA8  6 B */
// attributes: thunk
LONG __stdcall mmioSeek(HMMIO hmmio, LONG lOffset, int iOrigin)
{
  return __imp_mmioSeek(hmmio, lOffset, iOrigin);
}

/* ===== mmioOpenA ===== */
/* 62046BA8..62046BAE  6 B */
// attributes: thunk
HMMIO __stdcall mmioOpenA(LPSTR pszFileName, LPMMIOINFO pmmioinfo, DWORD fdwOpen)
{
  return __imp_mmioOpenA(pszFileName, pmmioinfo, fdwOpen);
}

/* ===== ?_JumpToContinuation@@YGXPAXPAUEHRegistrationNode@@@Z ===== */
/* 62046BAE..62046BDB  45 B */
void __stdcall _JumpToContinuation(
        void (__stdcall *a1)(void *, struct EHRegistrationNode *),
        struct EHRegistrationNode *a2)
{
  a1(a1, a2);
}

/* ===== sub_62046BE2 ===== */
/* 62046BE2..62046BE9  7 B */
// ?_CallMemberFunction0@@YGXPAX0@Z
// doubtful name
// positive sp value has been detected, the output may be wrong!
int __cdecl sub_62046BE2(int a1, int a2)
{
  __int32 v3; // [esp-8h] [ebp-8h]
  _UNKNOWN *retaddr; // [esp+0h] [ebp+0h] BYREF

  return ((int (*)(void))_InterlockedExchange((volatile __int32 *)&retaddr, v3))();
}

/* ===== sub_62046BE9 ===== */
/* 62046BE9..62046BF0  7 B */
// ?_CallMemberFunction0@@YGXPAX0@Z
// doubtful name
// positive sp value has been detected, the output may be wrong!
int __cdecl sub_62046BE9(int a1, int a2)
{
  __int32 v3; // [esp-8h] [ebp-8h]
  _UNKNOWN *retaddr; // [esp+0h] [ebp+0h] BYREF

  return ((int (*)(void))_InterlockedExchange((volatile __int32 *)&retaddr, v3))();
}

/* ===== sub_62046BF0 ===== */
/* 62046BF0..62046BF7  7 B */
// ?_CallMemberFunction0@@YGXPAX0@Z
// doubtful name
// positive sp value has been detected, the output may be wrong!
int __cdecl sub_62046BF0(int a1, int a2)
{
  __int32 v3; // [esp-8h] [ebp-8h]
  _UNKNOWN *retaddr; // [esp+0h] [ebp+0h] BYREF

  return ((int (*)(void))_InterlockedExchange((volatile __int32 *)&retaddr, v3))();
}

/* ===== ?_UnwindNestedFrames@@YGXPAUEHRegistrationNode@@PAUEHExceptionRecord@@@Z ===== */
/* 62046BF7..62046C46  79 B */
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
/* 62046C46..62046C7C  54 B */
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
/* 62046C7C..62046C96  26 B */
int __stdcall __CxxLongjmpUnwind(_DWORD *a1)
{
  return __FrameUnwindToState(a1[6], 0, a1[10], a1[7]);
}

/* ===== ?_CallCatchBlock2@@YAPAXPAUEHRegistrationNode@@PBU_s_FuncInfo@@PAXHK@Z ===== */
/* 62046C96..62046CEA  84 B */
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
/* 62046CEA..62046D0F  37 B */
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
/* 62046D0F..62046DC5  182 B */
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
/* 62046DC5..62046E3A  117 B */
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
/* 62046E3A..62046EB5  123 B */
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
        sub_6204898D();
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
    sub_6204898D();
  return &pTryBlockMap[v9];
}

/* ===== __global_unwind2 ===== */
/* 62046EB8..62046ED8  32 B */
void __cdecl _global_unwind2(PVOID TargetFrame)
{
  RtlUnwind(TargetFrame, &gu_return, 0, 0);
}

/* ===== __unwind_handler ===== */
/* 62046ED8..62046EFA  34 B */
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
/* 62046EFA..62046F62  104 B */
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
/* 62046F62..62046F85  35 B */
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
/* 62046F85..62046F8E  9 B */
void __stdcall _NLG_Notify1(int a1)
{
  JUMPOUT(0x62046F98);
}

/* ===== __NLG_Notify ===== */
/* 62046F8E..62046FA6  24 B */
int __userpurge _NLG_Notify@<eax>(int result@<eax>, int a2@<ebp>, int a3)
{
  dword_62058250[2] = *(_DWORD *)(a2 + 8);
  dword_62058250[1] = result;
  dword_62058250[3] = a2;
  return result;
}

/* ===== _memcpy ===== */
/* 62046FB0..620472E5  821 B */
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
        __asm { jmp     dword ptr ds:(loc_62047194+4)[eax*4]; Indirect Near Jump }
        return result;
    }
  }
  else
  {
    if ( ((unsigned __int8)a1 & 3) != 0 )
    {
      if ( Size >= 4 )
        __asm { jmp     dword ptr ds:(loc_6204700C+4)[eax*4]; Indirect Near Jump }
      __asm { jmp     dword ptr ds:TrailUp0[ecx*4]; jumptable 62046FE5 case 0 }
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

/* ===== __fpmath ===== */
/* 620472E5..620472FC  23 B */
int _fpmath()
{
  int result; // eax

  _cfltcvt_init();
  dword_6205B7E0 = _ms_p5_mp_test_fdiv();
  result = _setdefaultprecision();
  __asm { fnclex; Clear Exceptions (no wait) }
  return result;
}

/* ===== nullsub_2 ===== */
/* 620472FC..620472FD  1 B */
void nullsub_2()
{
  ;
}

/* ===== __cfltcvt_init ===== */
/* 620472FD..62047335  56 B */
int (__cdecl *_cfltcvt_init())(int, void *Src, int, size_t Size, int)
{
  int (__cdecl *result)(int, void *, int, size_t, int); // eax

  result = _cfltcvt;
  off_620582BC[0] = (void (__noreturn *)())_cropzeros;
  off_620582B8[0] = (void (__noreturn *)())_cfltcvt;
  off_620582C0[0] = (void (__noreturn *)())_fassign;
  off_620582C4[0] = (void (__noreturn *)())_forcdecpt;
  off_620582C8[0] = (void (__noreturn *)())_positive;
  off_620582CC = (void (__noreturn *)())_cfltcvt;
  return result;
}

/* ===== sub_62047335 ===== */
/* 62047335..62047345  16 B */
int __cdecl sub_62047335(int a1)
{
  int result; // eax

  result = dword_6205B7DC;
  dword_6205B7DC = a1;
  return result;
}

/* ===== __ftol ===== */
/* 62047348..6204736F  39 B */
__int64 __usercall _ftol@<edx:eax>(double a1@<st0>)
{
  return (__int64)a1;
}

/* ===== __beginthreadex ===== */
/* 6204736F..620473DA  107 B */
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
  v7 = (_DWORD *)sub_62048F07(1, 116);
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
  sub_62047567(v8);
  if ( LastError )
    _dosmaperr(LastError);
  return 0;
}

/* ===== __threadstartex@4 ===== */
/* 620473DA..6204743F  101 B */
void __stdcall __noreturn _threadstartex(DWORD *lpThreadParameter)
{
  unsigned int v1; // eax
  int v2; // [esp+0h] [ebp-28h]

  if ( !TlsSetValue(dwTlsIndex, lpThreadParameter) )
    _amsg_exit(0x10u);
  *lpThreadParameter = GetCurrentThreadId();
  if ( off_6205826C )
    off_6205826C();
  v1 = ((int (__stdcall *)(DWORD, int))lpThreadParameter[18])(lpThreadParameter[19], v2);
  _endthreadex(v1);
}

/* ===== __endthreadex ===== */
/* 62047476..620474A6  48 B */
/* 反编译返回空 */

/* ===== __onexit ===== */
/* 620474A8..62047526  126 B */
_onexit_t __cdecl _onexit(_onexit_t Func)
{
  unsigned int v1; // eax
  _onexit_t *v2; // ecx
  int v3; // eax
  char *v4; // eax
  int (__cdecl *v5)(); // esi
  int v6; // ecx

  _lockexit();
  v1 = sub_6204970B(dword_6205BED8);
  v2 = (_onexit_t *)dword_6205BED4;
  if ( v1 >= dword_6205BED4 - (int)dword_6205BED8 + 4 )
    goto LABEL_5;
  v3 = sub_6204970B(dword_6205BED8);
  v4 = (char *)sub_620493DC((LPVOID)dword_6205BED8, v3 + 16);
  if ( v4 )
  {
    v6 = dword_6205BED4 - (_DWORD)dword_6205BED8;
    dword_6205BED8 = v4;
    v2 = (_onexit_t *)&v4[4 * (v6 >> 2)];
    dword_6205BED4 = (int)v2;
LABEL_5:
    *v2 = Func;
    dword_6205BED4 += 4;
    v5 = Func;
    goto LABEL_6;
  }
  v5 = 0;
LABEL_6:
  _unlockexit();
  return v5;
}

/* ===== _atexit ===== */
/* 62047526..62047538  18 B */
int __cdecl atexit(void (__cdecl *Func)())
{
  return (_onexit((_onexit_t)Func) != 0) - 1;
}

/* ===== ___onexitinit ===== */
/* 62047538..62047567  47 B */
LPCVOID __onexitinit()
{
  _DWORD *v0; // eax
  LPCVOID result; // eax

  v0 = malloc(0x80u);
  dword_6205BED8 = v0;
  if ( !v0 )
    _amsg_exit(0x18u);
  *v0 = 0;
  result = dword_6205BED8;
  dword_6205BED4 = (int)dword_6205BED8;
  return result;
}

/* ===== sub_62047567 ===== */
/* 62047567..62047650  233 B */
void __cdecl sub_62047567(LPVOID lpMem)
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
    if ( dword_6205BEC8 == 3 )
    {
      _lock(9);
      ms_exc.registration.TryLevel = 0;
      block = __sbh_find_block(lpMem);
      v7 = block;
      if ( block )
        sub_62049BB8(block, lpMem);
      ms_exc.registration.TryLevel = -1;
      _unlock(9);
      v2 = v7 == 0;
    }
    else
    {
      if ( dword_6205BEC8 != 2 )
      {
LABEL_11:
        HeapFree(hHeap, 0, lpMem);
        return;
      }
      _lock(9);
      ms_exc.registration.TryLevel = 1;
      v3 = sub_6204AD0A(lpMem, &v4, &v6);
      v5 = v3;
      if ( v3 )
        sub_6204AD61(v4, v6, v3);
      ms_exc.registration.TryLevel = -1;
      _unlock(9);
      v2 = v5 == 0;
    }
    if ( !v2 )
      return;
    goto LABEL_11;
  }
}

/* ===== _malloc ===== */
/* 62047650..62047662  18 B */
void *__cdecl malloc(size_t Size)
{
  return (void *)_nh_malloc(Size, dword_6205B8A0);
}

/* ===== __nh_malloc ===== */
/* 62047662..6204768E  44 B */
int __cdecl _nh_malloc(size_t Size, int a2)
{
  int result; // eax

  if ( Size > 0xFFFFFFE0 )
    return 0;
  while ( 1 )
  {
    result = sub_6204768E(Size);
    if ( result || !a2 )
      break;
    if ( !_callnewh(Size) )
      return 0;
  }
  return result;
}

/* ===== sub_6204768E ===== */
/* 6204768E..6204778A  252 B */
LPVOID __cdecl sub_6204768E(unsigned int a1)
{
  LPVOID result; // eax
  SIZE_T v2; // esi
  int v3; // eax
  SIZE_T v4; // eax
  void *v5; // [esp+Ch] [ebp-1Ch]
  void *v6; // [esp+Ch] [ebp-1Ch]

  if ( dword_6205BEC8 == 3 )
  {
    if ( a1 <= dword_6205BEC0 )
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
  if ( dword_6205BEC8 != 2 )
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
  if ( v2 > dword_6205A4EC )
    return HeapAlloc(hHeap, 0, v2);
  _lock(9);
  v6 = (void *)sub_6204ADA6(v2 >> 4);
  _unlock(9);
  result = v6;
  if ( !v6 )
    return HeapAlloc(hHeap, 0, v2);
  return result;
}

/* ===== _div ===== */
/* 6204778A..620477AF  37 B */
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

/* ===== __CRT_INIT@12 ===== */
/* 620477AF..62047888  217 B */
int __stdcall _CRT_INIT(int a1, int a2, int a3)
{
  int v3; // ecx
  int v4; // eax

  if ( a2 == 1 )
  {
    dword_6205B7FC = GetVersion();
    if ( !sub_6204996E(1) )
      return 0;
    v3 = BYTE1(dword_6205B7FC);
    v4 = (unsigned __int8)dword_6205B7FC;
    dword_6205B7FC = HIWORD(dword_6205B7FC);
    dword_6205B804 = v4;
    dword_6205B808 = v3;
    dword_6205B800 = v3 + (v4 << 8);
    if ( !_mtinit() )
    {
      sub_620499CB();
      return 0;
    }
    dword_6205BEDC = (int)GetCommandLineA();
    dword_6205B7E8 = (char *)__crtGetEnvironmentStringsA();
    _ioinit();
    _setargv();
    _setenvp();
    _cinit();
    ++dword_6205B7E4;
  }
  else if ( a2 )
  {
    if ( a2 == 3 )
      _freeptd(0);
  }
  else
  {
    if ( dword_6205B7E4 <= 0 )
      return 0;
    --dword_6205B7E4;
    if ( !dword_6205B834 )
      _cexit();
    _ioterm();
    _mtterm();
    sub_620499CB();
  }
  return 1;
}

/* ===== DllEntryPoint ===== */
/* 62047888..62047925  157 B */
BOOL __stdcall DllEntryPoint(HINSTANCE hinstDLL, DWORD fdwReason, LPVOID lpReserved)
{
  bool v4; // zf
  BOOL v6; // eax
  BOOL fdwReasona; // [esp+18h] [ebp+Ch]

  if ( fdwReason )
  {
    if ( fdwReason != 1 && fdwReason != 2 )
      goto LABEL_10;
    if ( dword_6205BEE0 && !dword_6205BEE0(hinstDLL, fdwReason, lpReserved) )
      return 0;
    v4 = _CRT_INIT((int)hinstDLL, fdwReason, (int)lpReserved) == 0;
  }
  else
  {
    v4 = dword_6205B7E4 == 0;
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
        if ( dword_6205BEE0 )
          return dword_6205BEE0(hinstDLL, fdwReason, lpReserved);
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
/* 62047925..62047958  51 B */
void __cdecl __noreturn _amsg_exit(DWORD NumberOfBytesWritten)
{
  if ( dword_6205B7F0 == 1 || !dword_6205B7F0 && dword_6205B7F4 == 1 )
    _FF_MSGBANNER();
  _NMSG_WRITE(NumberOfBytesWritten);
  off_62058274(255);
}

/* ===== sub_62047969 ===== */
/* 62047969..62047985  28 B */
void *__thiscall sub_62047969(void *this, char a2)
{
  sub_62047A2B(this);
  if ( (a2 & 1) != 0 )
    sub_62046130(this);
  return this;
}

/* ===== ??0exception@@QAE@ABQBD@Z ===== */
/* 62047985..620479C2  61 B */
exception *__thiscall exception::exception(exception *this, const char **a2)
{
  size_t v3; // eax
  char *v4; // eax

  *(_DWORD *)this = &exception::`vftable';
  v3 = strlen(*a2);
  v4 = (char *)sub_620460E0(v3 + 1);
  *((_DWORD *)this + 1) = v4;
  if ( v4 )
    strcpy(v4, *a2);
  *((_DWORD *)this + 2) = 1;
  return this;
}

/* ===== ??0exception@@QAE@ABV0@@Z ===== */
/* 620479C2..62047A0C  74 B */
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
    v5 = (char *)sub_620460E0(v4 + 1);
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
/* 62047A0C..62047A2B  31 B */
exception *__thiscall exception::operator=(exception *this, struct exception *a2)
{
  if ( this != a2 )
  {
    sub_62047A2B(this);
    exception::exception(this, a2);
  }
  return this;
}

/* ===== sub_62047A2B ===== */
/* 62047A2B..62047A41  22 B */
void __thiscall sub_62047A2B(void *this)
{
  bool v1; // zf

  v1 = *((_DWORD *)this + 2) == 0;
  *(_DWORD *)this = &exception::`vftable';
  if ( !v1 )
    sub_62046130(*((LPVOID *)this + 1));
}

/* ===== ?what@exception@@UBEPBDXZ ===== */
/* 62047A41..62047A4E  13 B */
const char *__thiscall exception::what(exception *this)
{
  const char *result; // eax

  result = (const char *)*((_DWORD *)this + 1);
  if ( !result )
    return "Unknown exception";
  return result;
}

/* ===== ??1type_info@@UAE@XZ ===== */
/* 62047A4E..62047A77  41 B */
void __thiscall type_info::~type_info(type_info *this)
{
  void *v2; // esi

  *(_DWORD *)this = &type_info::`vftable';
  _lock(27);
  v2 = (void *)*((_DWORD *)this + 1);
  if ( v2 )
    sub_62047567(v2);
  _unlock(27);
}

/* ===== ??_Gtype_info@@UAEPAXI@Z ===== */
/* 62047A77..62047A93  28 B */
type_info *__thiscall type_info::`scalar deleting destructor'(type_info *this, char a2)
{
  type_info::~type_info(this);
  if ( (a2 & 1) != 0 )
    sub_62046130(this);
  return this;
}

/* ===== ??8type_info@@QBEHABV0@@Z ===== */
/* 62047A93..62047AAE  27 B */
BOOL __thiscall type_info::operator==(const char *this, int a2)
{
  return strcmp((const char *)(a2 + 9), this + 9) == 0;
}

/* ===== ??9type_info@@QBEHABV0@@Z ===== */
/* 62047AAE..62047ACA  28 B */
BOOL __thiscall type_info::operator!=(const char *this, int a2)
{
  return strcmp((const char *)(a2 + 9), this + 9) != 0;
}

/* ===== ?before@type_info@@QBEHABV1@@Z ===== */
/* 62047ACA..62047AE9  31 B */
BOOL __thiscall type_info::before(type_info *this, const struct type_info *a2)
{
  return strcmp((const char *)a2 + 9, (const char *)this + 9) > 0;
}

/* ===== sub_62047AE9 ===== */
/* 62047AE9..62047AED  4 B */
char *__thiscall sub_62047AE9(char *this)
{
  return this + 8;
}

/* ===== sub_62047AED ===== */
/* 62047AED..62047AF8  11 B */
_DWORD *__thiscall sub_62047AED(_DWORD *this, int a2)
{
  _DWORD *result; // eax

  result = this;
  *this = &type_info::`vftable';
  return result;
}

/* ===== sub_62047AF8 ===== */
/* 62047AF8..62047AFD  5 B */
void *__thiscall sub_62047AF8(void *this, int a2)
{
  return this;
}

/* ===== _strlen ===== */
/* 62047B00..62047B7B  123 B */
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
/* 62047B7C..62047B9B  31 B */
void _EH_prolog()
{
  __asm { retn; Return Near from Procedure }
}

/* ===== __CxxThrowException@8 ===== */
/* 62047B9B..62047BD5  58 B */
void __stdcall __noreturn _CxxThrowException(void *pExceptionObject, _ThrowInfo *pThrowInfo)
{
  DWORD dwExceptionCode[8]; // [esp+8h] [ebp-20h] BYREF

  qmemcpy(dwExceptionCode, dword_620555B8, sizeof(dwExceptionCode));
  dwExceptionCode[6] = (DWORD)pExceptionObject;
  dwExceptionCode[7] = (DWORD)pThrowInfo;
  RaiseException(dwExceptionCode[0], dwExceptionCode[1], dwExceptionCode[4], &dwExceptionCode[5]);
}

/* ===== _memcpy_0 ===== */
/* 62047BE0..62047F15  821 B */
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
        __asm { jmp     dword ptr ds:(loc_62047DC4+4)[eax*4]; Indirect Near Jump }
        return result;
    }
  }
  else
  {
    if ( ((unsigned __int8)a1 & 3) != 0 )
    {
      if ( Size >= 4 )
        __asm { jmp     dword ptr ds:(loc_62047C3C+4)[eax*4]; Indirect Near Jump }
      __asm { jmp     dword ptr ds:TrailUp0_0[ecx*4]; jumptable 62047C15 case 0 }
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

/* ===== ___InternalCxxFrameHandler ===== */
/* 62047F15..62047FB0  155 B */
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
  int (__cdecl *pForwardCompat)(); // ecx

  if ( *(_DWORD *)a5 != 429065504 )
    sub_6204898D();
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
/* 62047FB0..62048163  435 B */
void __usercall FindHandler(
        int a1@<edi>,
        int a2@<esi>,
        struct EHExceptionRecord *ExceptionRecord,
        struct EHRegistrationNode *a4,
        struct _CONTEXT *a5,
        void *a6,
        const struct _s_FuncInfo *a7,
        char a8,
        int a9,
        struct EHRegistrationNode *TargetFrame)
{
  struct EHExceptionRecord *v10; // esi
  int v11; // edi
  const struct _s_TryBlockMapEntry *v12; // ebx
  CatchableTypeArray *pCatchableTypeArray; // eax
  const struct _s_CatchableType **arrayOfCatchableTypes; // edi
  int v15; // [esp-Ch] [ebp-24h]
  int v16; // [esp-Ch] [ebp-24h]
  int v18; // [esp-8h] [ebp-20h]
  int v19; // [esp-8h] [ebp-20h]
  unsigned int v20; // [esp+0h] [ebp-18h] BYREF
  unsigned __int8 v21[4]; // [esp+4h] [ebp-14h]
  int state; // [esp+8h] [ebp-10h]
  int nCatches; // [esp+Ch] [ebp-Ch]
  int nCatchableTypes; // [esp+10h] [ebp-8h]
  unsigned int v25; // [esp+14h] [ebp-4h] BYREF
  const struct _s_HandlerType *ExceptionRecorda; // [esp+20h] [ebp+8h]

  v21[0] = 0;
  state = a4->state;
  if ( state < -1 || state >= a7->maxState )
    sub_6204898D();
  v10 = ExceptionRecord;
  if ( ExceptionRecord->ExceptionCode != -529697949 )
    goto LABEL_35;
  if ( ExceptionRecord->NumberParameters == 3
    && ExceptionRecord->params.magicNumber == 429065504
    && !ExceptionRecord->params.pThrowInfo )
  {
    if ( !*(_DWORD *)(_getptd(a1, a2) + 108) )
      return;
    v10 = *(struct EHExceptionRecord **)(_getptd(v15, v18) + 108);
    a5 = *(struct _CONTEXT **)(_getptd(v16, v19) + 112);
    v21[0] = 1;
    if ( !_ValidateRead(v10, 1u) )
      sub_6204898D();
    if ( v10->ExceptionCode != -529697949 )
      goto LABEL_35;
    if ( v10->NumberParameters == 3 && v10->params.magicNumber == 429065504 && !v10->params.pThrowInfo )
      sub_6204898D();
  }
  if ( v10->ExceptionCode != -529697949 || v10->NumberParameters != 3 || v10->params.magicNumber != 429065504 )
  {
LABEL_35:
    if ( a8 )
      terminate();
    FindHandlerForForeignException(v10, a4, a5, a6, a7, state, a9, TargetFrame);
    return;
  }
  v11 = state;
  v12 = (const struct _s_TryBlockMapEntry *)_GetRangeOfTrysToCheck(a7, a9, state, &v25, &v20);
  while ( v25 < v20 )
  {
    if ( v12->tryLow <= v11 && v11 <= v12->tryHigh )
    {
      ExceptionRecorda = (const struct _s_HandlerType *)v12->pHandlerArray;
      nCatches = v12->nCatches;
      if ( nCatches > 0 )
      {
        while ( 1 )
        {
          pCatchableTypeArray = v10->params.pThrowInfo->pCatchableTypeArray;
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
        while ( !TypeMatch(ExceptionRecorda, *arrayOfCatchableTypes, v10->params.pThrowInfo) )
        {
          --nCatchableTypes;
          ++arrayOfCatchableTypes;
          if ( nCatchableTypes <= 0 )
            goto LABEL_27;
        }
        CatchIt(
          (PEXCEPTION_RECORD)v10,
          a4,
          a5,
          a6,
          a7,
          ExceptionRecorda,
          *arrayOfCatchableTypes,
          v12,
          a9,
          TargetFrame,
          v21[0]);
      }
LABEL_30:
      v11 = state;
    }
    ++v25;
    ++v12;
  }
  if ( a8 )
    unknown_libname_7(v10, 1);
}

/* ===== ?FindHandlerForForeignException@@YAXPAUEHExceptionRecord@@PAUEHRegistrationNode@@PAU_CONTEXT@@PAXPBU_s_FuncInfo@@HH1@Z ===== */
/* 62048163..6204820D  170 B */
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
/* 6204820D..6204826A  93 B */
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
/* 6204826A..62048308  158 B */
void __cdecl __FrameUnwindToState(int a1, int a2, int a3, int a4)
{
  int i; // esi
  int v5; // eax

  for ( i = *(_DWORD *)(a1 + 8); i != a4; i = *(_DWORD *)(*(_DWORD *)(a3 + 8) + 8 * i) )
  {
    if ( i <= -1 || i >= *(_DWORD *)(a3 + 4) )
      sub_6204898D();
    v5 = *(_DWORD *)(*(_DWORD *)(a3 + 8) + 8 * i + 4);
    if ( v5 )
      _CallSettingFrame(v5, a1, 259);
  }
  *(_DWORD *)(a1 + 8) = i;
}

/* ===== unknown_libname_6 ===== */
/* 62048308..6204831E  22 B */
// Microsoft VisualC 2-14/net runtime
int __cdecl unknown_libname_6(_DWORD **a1)
{
  if ( **a1 == -529697949 )
    terminate();
  return 0;
}

/* ===== ?CatchIt@@YAXPAUEHExceptionRecord@@PAUEHRegistrationNode@@PAU_CONTEXT@@PAXPBU_s_FuncInfo@@PBU_s_HandlerType@@PBU_s_CatchableType@@PBU_s_TryBlockMapEntry@@H1E@Z ===== */
/* 6204831E..62048399  123 B */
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
/* 62048399..620484B4  283 B */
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
    unknown_libname_7(a1, v8);
  }
  return v9;
}

/* ===== ?ExFilterRethrow@@YAHPAU_EXCEPTION_POINTERS@@@Z ===== */
/* 620484B4..620484DE  42 B */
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
/* 620484DE..620486A2  452 B */
void __cdecl BuildCatchObject(
        struct EHExceptionRecord *a1,
        struct EHRegistrationNode *a2,
        const struct _s_HandlerType *a3,
        const struct _s_CatchableType *a4)
{
  TypeDescriptor *pType; // eax
  ptrdiff_t dispCatchObj; // eax
  void **v6; // edi
  void *pExceptionObject; // eax
  void *v8; // eax
  const void *v9; // eax
  void *v10; // [esp-8h] [ebp-30h]
  size_t sizeOrOffset; // [esp-4h] [ebp-2Ch]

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
          if ( _ValidateRead(a1->params.pExceptionObject, 1u) && _ValidateWrite(v6, 1u) )
          {
            pExceptionObject = a1->params.pExceptionObject;
            *v6 = pExceptionObject;
            v8 = AdjustPointer(pExceptionObject, &a4->thisDisplacement);
LABEL_8:
            *v6 = v8;
            return;
          }
LABEL_25:
          sub_6204898D();
        }
        if ( (a4->properties & 1) != 0 )
        {
          if ( !_ValidateRead(a1->params.pExceptionObject, 1u) || !_ValidateWrite(v6, 1u) )
            goto LABEL_25;
          memcpy(v6, a1->params.pExceptionObject, a4->sizeOrOffset);
          if ( a4->sizeOrOffset == 4 && *v6 )
          {
            v8 = AdjustPointer(*v6, &a4->thisDisplacement);
            goto LABEL_8;
          }
        }
        else
        {
          v10 = a1->params.pExceptionObject;
          if ( a4->copyFunction )
          {
            if ( !_ValidateRead(v10, 1u) || !_ValidateWrite(v6, 1u) || !_ValidateExecute((FARPROC)a4->copyFunction) )
              goto LABEL_25;
            if ( (a4->properties & 4) != 0 )
            {
              AdjustPointer(a1->params.pExceptionObject, &a4->thisDisplacement);
              sub_62046BF0((int)v6, (int)a4->copyFunction);
            }
            else
            {
              AdjustPointer(a1->params.pExceptionObject, &a4->thisDisplacement);
              sub_62046BE9((int)v6, (int)a4->copyFunction);
            }
          }
          else
          {
            if ( !_ValidateRead(v10, 1u) || !_ValidateWrite(v6, 1u) )
              goto LABEL_25;
            sizeOrOffset = a4->sizeOrOffset;
            v9 = AdjustPointer(a1->params.pExceptionObject, &a4->thisDisplacement);
            memcpy(v6, v9, sizeOrOffset);
          }
        }
      }
    }
  }
}

/* ===== unknown_libname_7 ===== */
/* 620486A2..62048709  103 B */
// Microsoft VisualC 2-14/net runtime
int __cdecl unknown_libname_7(int a1)
{
  int result; // eax
  int v2; // ecx

  result = a1;
  if ( a1 )
  {
    v2 = *(_DWORD *)(*(_DWORD *)(a1 + 28) + 4);
    if ( v2 )
      return sub_62046BE2(*(_DWORD *)(a1 + 24), v2);
  }
  return result;
}

/* ===== ?AdjustPointer@@YAPAXPAXABUPMD@@@Z ===== */
/* 62048709..6204872C  35 B */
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
/* 62048730..6204877C  76 B */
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
/* 6204877C..620487D0  84 B */
int _mtinit()
{
  DWORD *v0; // eax
  DWORD *v1; // esi
  DWORD CurrentThreadId; // eax

  _mtinitlocks();
  dwTlsIndex = TlsAlloc();
  if ( dwTlsIndex == -1 )
    return 0;
  v0 = (DWORD *)sub_62048F07(1, 116);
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
/* 620487D0..620487EE  30 B */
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
/* 620487EE..62048801  19 B */
int __cdecl _initptd(int a1)
{
  int result; // eax

  result = a1;
  *(_DWORD *)(a1 + 80) = dword_62058438;
  *(_DWORD *)(a1 + 20) = 1;
  return result;
}

/* ===== __getptd ===== */
/* 62048801..62048868  103 B */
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
    v2 = (_DWORD *)sub_62048F07(1, 116);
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
/* 62048868..62048908  160 B */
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
        sub_62047567(Value[9]);
      if ( Value[10] )
        sub_62047567(Value[10]);
      if ( Value[12] )
        sub_62047567(Value[12]);
      if ( Value[14] )
        sub_62047567(Value[14]);
      if ( Value[16] )
        sub_62047567(Value[16]);
      if ( Value[17] )
        sub_62047567(Value[17]);
      if ( Value[20] != dword_62058438 )
        sub_62047567(Value[20]);
      sub_62047567(Value);
    }
    return TlsSetValue(dwTlsIndex, 0);
  }
  return result;
}

/* ===== GetCurrentThreadId ===== */
/* 62048908..6204890E  6 B */
// attributes: thunk
DWORD __stdcall GetCurrentThreadId()
{
  return __imp_GetCurrentThreadId();
}

/* ===== GetCurrentThread ===== */
/* 6204890E..62048914  6 B */
// attributes: thunk
HANDLE __stdcall GetCurrentThread()
{
  return __imp_GetCurrentThread();
}

/* ===== ?terminate@@YAXXZ ===== */
/* 62048914..62048975  97 B */
void __cdecl __noreturn terminate()
{
  _DWORD *v0; // eax

  if ( _getptd()[24] )
  {
    v0 = _getptd();
    ((void (*)(void))v0[24])();
  }
  abort();
}

/* ===== ?unexpected@@YAXXZ ===== */
/* 62048975..6204898D  24 B */
void __cdecl __noreturn unexpected()
{
  _DWORD *v0; // eax

  if ( _getptd()[25] )
  {
    v0 = _getptd();
    ((void (*)(void))v0[25])();
  }
  terminate();
}

/* ===== sub_6204898D ===== */
/* 6204898D..620489E3  86 B */
void __thiscall __noreturn sub_6204898D(EXCEPTION_POINTERS *this)
{
  int v1; // [esp-Ch] [ebp-24h] BYREF
  CPPEH_RECORD ms_exc; // [esp+0h] [ebp-18h]

  ms_exc.registration.ScopeTable = stru_62055638;
  ms_exc.registration.ExceptionHandler = _except_handler3;
  ms_exc.registration.Next = (struct _EH3_EXCEPTION_REGISTRATION *)NtCurrentTeb()->NtTib.ExceptionList;
  ms_exc.exc_ptr = this;
  ms_exc.old_esp = (DWORD)&v1;
  ms_exc.registration.TryLevel = 0;
  if ( off_620582B4 )
  {
    ms_exc.registration.TryLevel = 1;
    off_620582B4();
  }
  ms_exc.registration.TryLevel = -1;
  terminate();
}

/* ===== __setdefaultprecision ===== */
/* 620489E3..620489F5  18 B */
unsigned int _setdefaultprecision()
{
  return _controlfp(0x10000u, 0x30000u);
}

/* ===== __ms_p5_test_fdiv ===== */
/* 620489F5..62048A33  62 B */
BOOL _ms_p5_test_fdiv()
{
  return 4195835.0 - 4195835.0 / 3145727.0 * 3145727.0 > 1.0;
}

/* ===== __ms_p5_mp_test_fdiv ===== */
/* 62048A33..62048A5C  41 B */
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
/* 62048A5C..62048AB6  90 B */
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
      if ( dword_6205A670 <= 1 )
        v2 = *((_BYTE *)off_6205A67C + 2 * *v1) & 4;
      else
        v2 = _isctype(*v1, 4);
    }
    while ( v2 );
  }
  result = *v1;
  *v1 = byte_6205A674;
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
/* 62048B1C..62048B5A  62 B */
_DWORD *__cdecl _fassign(int a1, _DWORD *a2, int a3)
{
  _DWORD *result; // eax
  _DWORD v4[2]; // [esp+0h] [ebp-8h] BYREF

  if ( a1 )
  {
    sub_6204C63F(v4, a3);
    result = a2;
    *a2 = v4[0];
    a2[1] = v4[1];
  }
  else
  {
    sub_6204C69A(&a3, a3);
    result = a2;
    *a2 = a3;
  }
  return result;
}

/* ===== __cftoe ===== */
/* 62048B5A..62048BBB  97 B */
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
/* 62048BBB..62048C7D  194 B */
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
    *++v5 = byte_6205A674;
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
/* 62048C7D..62048CD2  85 B */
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
/* 62048CD2..62048D79  167 B */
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
    *v8 = byte_6205A674;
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
/* 62048D79..62048E0C  147 B */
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
/* 62048E0C..62048E5D  81 B */
char *__cdecl _cfltcvt(double *a1, char *Src, int a3, size_t Size, int a5)
{
  if ( a3 == 101 || a3 == 69 )
    return (char *)_cftoe(a1, (int)Src, Size, a5);
  if ( a3 == 102 )
    return _cftof(a1, Src, Size);
  return _cftog(a1, Src, Size, a5);
}

/* ===== __shift ===== */
/* 62048E5D..62048E82  37 B */
void __cdecl _shift(const char *Src, int a2)
{
  size_t v2; // eax

  if ( a2 )
  {
    v2 = strlen(Src);
    memcpy((void *)&Src[a2], Src, v2 + 1);
  }
}

/* ===== __dosmaperr ===== */
/* 62048E82..62048EF5  115 B */
int *__cdecl _dosmaperr(unsigned int a1)
{
  int v1; // esi
  int *v2; // eax
  int *result; // eax

  v1 = 0;
  *__doserrno() = a1;
  v2 = &dword_620582D0;
  do
  {
    if ( a1 == *v2 )
    {
      result = _errno();
      *result = dword_620582D4[2 * v1];
      return result;
    }
    v2 += 2;
    ++v1;
  }
  while ( (int)v2 < (int)dword_62058438 );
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
/* 62048EF5..62048EFE  9 B */
int *__cdecl _errno()
{
  return _getptd() + 2;
}

/* ===== ___doserrno ===== */
/* 62048EFE..62048F07  9 B */
unsigned int *__cdecl __doserrno()
{
  return _getptd() + 3;
}

/* ===== sub_62048F07 ===== */
/* 62048F07..62049044  317 B */
int __cdecl sub_62048F07(int a1, int a2)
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
      if ( dword_6205BEC8 == 3 )
      {
        if ( v5 > dword_6205BEC0 )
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
      if ( dword_6205BEC8 == 2 && v2 <= dword_6205A4EC )
      {
        _lock(9);
        v4 = (LPVOID)sub_6204ADA6(v2 >> 4);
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
    if ( v4 || !dword_6205B8A0 )
      return (int)v4;
    result = _callnewh(v2);
    if ( !result )
      return result;
  }
}

/* ===== __cinit ===== */
/* 62049044..62049071  45 B */
void _cinit()
{
  if ( off_62058268 )
    off_62058268();
  _initterm(&First, &Last);
  _initterm(&dword_62058000, &dword_62058010);
}

/* ===== _exit ===== */
/* 62049071..62049082  17 B */
void __cdecl __noreturn exit(int Code)
{
  doexit(Code, 0, 0);
}

/* ===== __exit ===== */
/* 62049082..62049093  17 B */
void __cdecl __noreturn _exit(int Code)
{
  doexit(Code, 1, 0);
}

/* ===== __cexit ===== */
/* 62049093..620490A2  15 B */
void __cdecl _cexit()
{
  doexit(0, 0, 1);
}

/* ===== __c_exit ===== */
/* 620490A2..620490B1  15 B */
void __cdecl _c_exit()
{
  doexit(0, 1, 1);
}

/* ===== _doexit ===== */
/* 620490B1..62049154  163 B */
int __cdecl doexit(UINT uExitCode, int a2, int a3)
{
  HANDLE CurrentProcess; // eax
  void (**v4)(void); // esi

  _lockexit();
  if ( dword_6205B838 == 1 )
  {
    CurrentProcess = GetCurrentProcess();
    TerminateProcess(CurrentProcess, uExitCode);
  }
  dword_6205B834 = 1;
  byte_6205B830 = a3;
  if ( !a2 )
  {
    if ( dword_6205BED8 )
    {
      v4 = (void (**)(void))(dword_6205BED4 - 4);
      if ( dword_6205BED4 - 4 >= (unsigned int)dword_6205BED8 )
      {
        do
        {
          if ( *v4 )
            (*v4)();
          --v4;
        }
        while ( v4 >= dword_6205BED8 );
      }
    }
    _initterm(&dword_62058028, &dword_6205802C);
  }
  _initterm(&dword_62058030, &dword_62058038);
  if ( !a3 )
  {
    dword_6205B838 = 1;
    ExitProcess(uExitCode);
  }
  return _unlockexit();
}

/* ===== __lockexit ===== */
/* 62049156..6204915F  9 B */
int _lockexit()
{
  return _lock(13);
}

/* ===== __unlockexit ===== */
/* 6204915F..62049168  9 B */
int _unlockexit()
{
  return _unlock(13);
}

/* ===== __initterm ===== */
/* 62049168..62049182  26 B */
void __cdecl _initterm(_PVFV *First, _PVFV *Last)
{
  while ( First < Last )
  {
    if ( *First )
      (*First)();
    ++First;
  }
}

/* ===== __XcptFilter ===== */
/* 62049182..620492C0  318 B */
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
        v7 = dword_620584B0;
        if ( dword_620584B0 < dword_620584B0 + dword_620584B4 )
        {
          v8 = 12 * dword_620584B0;
          do
          {
            v8 += 12;
            *(_DWORD *)(v8 + v2[20] - 4) = 0;
            ++v7;
          }
          while ( v7 < dword_620584B0 + dword_620584B4 );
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
/* 620492C0..620492FA  58 B */
_DWORD *__cdecl xcptlookup(int a1, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a2;
  if ( *a2 != a1 )
  {
    do
      result += 3;
    while ( result < &a2[3 * dword_620584BC] && *result != a1 );
  }
  if ( result >= &a2[3 * dword_620584BC] || *result != a1 )
    return 0;
  return result;
}

/* ===== __except_handler3 ===== */
/* 62049304..620493C1  189 B */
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
/* 620493C1..620493DC  27 B */
int __stdcall _seh_longjmp_unwind(int a1)
{
  return _local_unwind2(*(_DWORD *)(a1 + 24), *(_DWORD *)(a1 + 28));
}

/* ===== sub_620493DC ===== */
/* 620493DC..6204970B  815 B */
void *__cdecl sub_620493DC(LPVOID lpMem, SIZE_T dwBytes)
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
    if ( dword_6205BEC8 == 3 )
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
            if ( v4 <= dword_6205BEC0 )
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
                  sub_62049BB8(v16, lpMem);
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
                sub_62049BB8(v16, lpMem);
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
        if ( v17 || !dword_6205B8A0 )
          break;
        if ( !_callnewh(v4) )
          return 0;
      }
    }
    else if ( dword_6205BEC8 == 2 )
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
          v8 = (unsigned __int8 *)sub_6204AD0A(v2, &v12, &v15);
          v9 = v8;
          v14 = v8;
          if ( v8 )
          {
            if ( v4 < dword_6205A4EC )
            {
              if ( sub_6204B0D2(v12, v15, v8, v4 >> 4) )
              {
                v17 = lpMem;
              }
              else
              {
                v17 = (void *)sub_6204ADA6(v4 >> 4);
                if ( v17 )
                {
                  v10 = 16 * *v9;
                  v13 = v10;
                  if ( v10 >= v4 )
                    v10 = v4;
                  memcpy_0(v17, lpMem, v10);
                  sub_6204AD61(v12, v15, v9);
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
                sub_6204AD61(v12, v15, v9);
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
        if ( v17 || !dword_6205B8A0 )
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
        if ( result || !dword_6205B8A0 )
          break;
        if ( !_callnewh(v4) )
          return 0;
      }
    }
  }
  else
  {
    sub_62047567(lpMem);
    return 0;
  }
  return result;
}

/* ===== sub_6204970B ===== */
/* 6204970B..620497F9  238 B */
SIZE_T __cdecl sub_6204970B(_DWORD *lpMem)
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

  if ( dword_6205BEC8 == 3 )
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
    if ( dword_6205BEC8 != 2 )
      return HeapSize(hHeap, 0, lpMem);
    _lock(9);
    ms_exc.registration.TryLevel = 1;
    v3 = (unsigned __int8 *)sub_6204AD0A(lpMem, v5, v7);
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

/* ===== sub_620497F9 ===== */
/* 620497F9..62049826  45 B */
char __cdecl sub_620497F9(int a1)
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

/* ===== sub_62049826 ===== */
/* 62049826..6204996E  328 B */
int sub_62049826()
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
    sub_620497F9((int)v12);
    return 3 - (v12[0] < 6u);
  }
  return result;
}

/* ===== sub_6204996E ===== */
/* 6204996E..620499CB  93 B */
int __cdecl sub_6204996E(int a1)
{
  int v1; // eax
  int v2; // eax

  hHeap = HeapCreate(a1 == 0, 0x1000u, 0);
  if ( !hHeap )
    return 0;
  v1 = sub_62049826();
  dword_6205BEC8 = v1;
  if ( v1 == 3 )
  {
    v2 = __sbh_heap_init(1016);
  }
  else
  {
    if ( v1 != 2 )
      return 1;
    v2 = sub_6204AAAE();
  }
  if ( !v2 )
  {
    HeapDestroy(hHeap);
    return 0;
  }
  return 1;
}

/* ===== sub_620499CB ===== */
/* 620499CB..62049A73  168 B */
BOOL sub_620499CB()
{
  int v0; // ebx
  LPVOID *v1; // esi
  _UNKNOWN **v2; // esi
  void *v3; // eax

  if ( dword_6205BEC8 == 3 )
  {
    v0 = 0;
    if ( dword_6205BEB8 > 0 )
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
      while ( v0 < dword_6205BEB8 );
    }
    HeapFree(hHeap, 0, lp);
  }
  else if ( dword_6205BEC8 == 2 )
  {
    v2 = &off_620584C8;
    do
    {
      v3 = v2[4];
      if ( v3 )
        VirtualFree(v3, 0, 0x8000u);
      v2 = (_UNKNOWN **)*v2;
    }
    while ( v2 != &off_620584C8 );
  }
  return HeapDestroy(hHeap);
}

/* ===== ___sbh_heap_init ===== */
/* 62049B45..62049B8D  72 B */
int __cdecl __sbh_heap_init(int a1)
{
  int result; // eax

  result = (int)HeapAlloc(hHeap, 0, 0x140u);
  lp = (LPVOID)result;
  if ( result )
  {
    dword_6205BEB4 = 0;
    dword_6205BEB8 = 0;
    dword_6205BEAC = result;
    dword_6205BEC0 = a1;
    dword_6205BEA4 = 16;
    return 1;
  }
  return result;
}

/* ===== ___sbh_find_block ===== */
/* 62049B8D..62049BB8  43 B */
char *__cdecl __sbh_find_block(int a1)
{
  char *result; // eax

  for ( result = (char *)lp; result < (char *)lp + 20 * dword_6205BEB8; result += 20 )
  {
    if ( (unsigned int)(a1 - *((_DWORD *)result + 3)) < 0x100000 )
      return result;
  }
  return 0;
}

/* ===== sub_62049BB8 ===== */
/* 62049BB8..62049EE1  809 B */
_DWORD *__cdecl sub_62049BB8(_DWORD *a1, int a2)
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
      if ( dword_6205BEB4 )
      {
        VirtualFree((LPVOID)(*((_DWORD *)dword_6205BEB4 + 3) + (dword_6205BEA8 << 15)), 0x8000u, 0x4000u);
        *((_DWORD *)dword_6205BEB4 + 2) |= 0x80000000 >> dword_6205BEA8;
        *(_DWORD *)(*((_DWORD *)dword_6205BEB4 + 4) + 4 * dword_6205BEA8 + 196) = 0;
        --*(_BYTE *)(*((_DWORD *)dword_6205BEB4 + 4) + 67);
        v18 = (LPVOID *)dword_6205BEB4;
        if ( !*(_BYTE *)(*((_DWORD *)dword_6205BEB4 + 4) + 67) )
        {
          *((_DWORD *)dword_6205BEB4 + 1) &= ~1u;
          v18 = (LPVOID *)dword_6205BEB4;
        }
        if ( v18[2] == (LPVOID)-1 )
        {
          VirtualFree(v18[3], 0, 0x8000u);
          HeapFree(hHeap, 0, *((LPVOID *)dword_6205BEB4 + 4));
          memcpy(
            dword_6205BEB4,
            (char *)dword_6205BEB4 + 20,
            (size_t)lp + 20 * dword_6205BEB8 - (_DWORD)dword_6205BEB4 - 20);
          --dword_6205BEB8;
          if ( a1 > dword_6205BEB4 )
            a1 -= 5;
          dword_6205BEAC = (int)lp;
        }
      }
      result = a1;
      dword_6205BEA8 = v4;
      dword_6205BEB4 = a1;
    }
  }
  return result;
}

/* ===== ___sbh_alloc_block ===== */
/* 62049EE1..6204A1EA  777 B */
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

  v32 = (char *)lp + 20 * dword_6205BEB8;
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
  i = (char *)dword_6205BEAC;
  v34 = (char *)dword_6205BEAC;
  if ( dword_6205BEAC < (unsigned int)lp + 20 * dword_6205BEB8 )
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
      v4 = i == (char *)dword_6205BEAC;
      v34 = i;
      if ( (unsigned int)i >= dword_6205BEAC )
        break;
      if ( v2 & *(_DWORD *)i | v30 & *((_DWORD *)i + 1) )
      {
        v4 = i == (char *)dword_6205BEAC;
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
          v6 = i == (char *)dword_6205BEAC;
          v34 = i;
          if ( (unsigned int)i >= dword_6205BEAC )
            break;
          if ( *((_DWORD *)i + 2) )
          {
            v6 = i == (char *)dword_6205BEAC;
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
  dword_6205BEAC = (int)i;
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
  if ( v4 && i == dword_6205BEB4 && v33 == dword_6205BEA8 )
    dword_6205BEB4 = 0;
  *v8 = v33;
  return v24 + 1;
}

/* ===== ___sbh_alloc_new_region ===== */
/* 6204A1EA..6204A29B  177 B */
char *__sbh_alloc_new_region()
{
  int v0; // eax
  void *v1; // eax
  char *v2; // esi
  LPVOID v3; // eax
  LPVOID v4; // eax

  v0 = dword_6205BEB8;
  if ( dword_6205BEB8 == dword_6205BEA4 )
  {
    v1 = HeapReAlloc(hHeap, 0, lp, 4 * (5 * dword_6205BEA4 + 80));
    if ( !v1 )
      return 0;
    dword_6205BEA4 += 16;
    lp = v1;
    v0 = dword_6205BEB8;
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
  ++dword_6205BEB8;
  **((_DWORD **)v2 + 4) = -1;
  return v2;
}

/* ===== ___sbh_alloc_new_group ===== */
/* 6204A29B..6204A396  251 B */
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
/* 6204A396..6204A68C  758 B */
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
/* 6204A75D..6204AA8C  815 B */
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

  if ( IsBadWritePtr(::lp, 20 * dword_6205BEB8) )
    return -1;
  v1 = ::lp;
  v22 = ::lp;
  v28 = 0;
  if ( dword_6205BEB8 <= 0 )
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
      if ( v28 < dword_6205BEB8 )
        continue;
      return 0;
    }
    break;
  }
  return -2;
}

/* ===== sub_6204AA8C ===== */
/* 6204AA8C..6204AA92  6 B */
int sub_6204AA8C()
{
  return dword_6205A4EC;
}

/* ===== sub_6204AAAE ===== */
/* 6204AAAE..6204ABF2  324 B */
int *sub_6204AAAE()
{
  int *v0; // esi
  _DWORD *v1; // eax
  _DWORD *v2; // edi
  int *v3; // eax
  int v4; // ebp
  int v5; // edx

  if ( dword_620584D8 == -1 )
  {
    v0 = (int *)&off_620584C8;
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
    if ( v0 != (int *)&off_620584C8 )
      HeapFree(hHeap, 0, v0);
    return 0;
  }
  if ( !VirtualAlloc(v1, 0x10000u, 0x1000u, 4u) )
  {
    VirtualFree(v2, 0, 0x8000u);
    goto LABEL_19;
  }
  if ( v0 == (int *)&off_620584C8 )
  {
    if ( !off_620584C8 )
      off_620584C8 = &off_620584C8;
    if ( !lpMem )
      lpMem = &off_620584C8;
  }
  else
  {
    *v0 = (int)&off_620584C8;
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

/* ===== sub_6204ABF2 ===== */
/* 6204ABF2..6204AC48  86 B */
_UNKNOWN **__cdecl sub_6204ABF2(LPVOID *lpMem)
{
  _UNKNOWN **result; // eax

  result = (_UNKNOWN **)VirtualFree(lpMem[4], 0, 0x8000u);
  if ( off_6205A4E8 == (_UNKNOWN **)lpMem )
  {
    result = (_UNKNOWN **)lpMem[1];
    off_6205A4E8 = result;
  }
  if ( lpMem == (LPVOID *)&off_620584C8 )
  {
    dword_620584D8 = -1;
  }
  else
  {
    *(_DWORD *)lpMem[1] = *lpMem;
    *((_DWORD *)*lpMem + 1) = lpMem[1];
    return (_UNKNOWN **)HeapFree(hHeap, 0, lpMem);
  }
  return result;
}

/* ===== sub_6204AC48 ===== */
/* 6204AC48..6204AD0A  194 B */
void __cdecl sub_6204AC48(int a1)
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
          --dword_6205B83C;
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
          sub_6204ABF2((LPVOID *)v5);
      }
    }
  }
  while ( v1 != lpMem && a1 > 0 );
}

/* ===== sub_6204AD0A ===== */
/* 6204AD0A..6204AD61  87 B */
unsigned int __cdecl sub_6204AD0A(unsigned int a1, _DWORD *a2, unsigned int *a3)
{
  _UNKNOWN **v3; // ecx

  v3 = &off_620584C8;
  while ( a1 <= (unsigned int)v3[4] || a1 >= (unsigned int)v3[5] )
  {
    v3 = (_UNKNOWN **)*v3;
    if ( v3 == &off_620584C8 )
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

/* ===== sub_6204AD61 ===== */
/* 6204AD61..6204ADA6  69 B */
void __cdecl sub_6204AD61(int a1, int a2, _BYTE *a3)
{
  _DWORD *v3; // eax
  bool v4; // zf

  v3 = (_DWORD *)(a1 + 8 * ((a2 - *(_DWORD *)(a1 + 16)) >> 12) + 24);
  *v3 += (unsigned __int8)*a3;
  *a3 = 0;
  v4 = *v3 == 240;
  v3[1] = 241;
  if ( v4 && ++dword_6205B83C == 32 )
    sub_6204AC48(16);
}

/* ===== sub_6204ADA6 ===== */
/* 6204ADA6..6204AFAE  520 B */
_DWORD *__cdecl sub_6204ADA6(unsigned int a1)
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

  v1 = (char *)off_6205A4E8;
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
            result = (_DWORD *)sub_6204AFAE(v4, *(_DWORD *)v3, a1);
            if ( result )
            {
LABEL_21:
              off_6205A4E8 = (_UNKNOWN **)v1;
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
            result = (_DWORD *)sub_6204AFAE(v19, *(_DWORD *)v3, v5);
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
  while ( v1 != (char *)off_6205A4E8 );
  v7 = (char *)&off_620584C8;
  while ( *((_DWORD *)v7 + 4) == -1 || !*((_DWORD *)v7 + 3) )
  {
    v7 = *(char **)v7;
    if ( v7 == (char *)&off_620584C8 )
    {
      v15 = sub_6204AAAE();
      if ( v15 )
      {
        v16 = v15[4];
        *(_BYTE *)(v16 + 8) = v5;
        off_6205A4E8 = (_UNKNOWN **)v15;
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
  off_6205A4E8 = (_UNKNOWN **)v7;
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

/* ===== sub_6204AFAE ===== */
/* 6204AFAE..6204B0D2  292 B */
int __cdecl sub_6204AFAE(int a1, unsigned int a2, unsigned int a3)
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

/* ===== sub_6204B0D2 ===== */
/* 6204B0D2..6204B17B  169 B */
int __cdecl sub_6204B0D2(int a1, _DWORD *a2, _BYTE *a3, unsigned int a4)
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

/* ===== __mtinitlocks ===== */
/* 6204B2D9..6204B302  41 B */
void _mtinitlocks()
{
  InitializeCriticalSection(lpCriticalSection);
  InitializeCriticalSection(off_6205A524);
  InitializeCriticalSection(off_6205A514);
  InitializeCriticalSection(off_6205A4F4);
}

/* ===== __mtdeletelocks ===== */
/* 6204B302..6204B36E  108 B */
void _mtdeletelocks()
{
  LPCRITICAL_SECTION *v0; // esi

  v0 = &dword_6205A4F0;
  do
  {
    if ( *v0 && v0 != &lpCriticalSection && v0 != &off_6205A524 && v0 != &off_6205A514 && v0 != &off_6205A4F4 )
    {
      DeleteCriticalSection(*v0);
      sub_62047567(*v0);
    }
    ++v0;
  }
  while ( (int)v0 < (int)dword_6205A5B0 );
  DeleteCriticalSection(off_6205A514);
  DeleteCriticalSection(off_6205A524);
  DeleteCriticalSection(lpCriticalSection);
  DeleteCriticalSection(off_6205A4F4);
}

/* ===== __lock ===== */
/* 6204B36E..6204B3CF  97 B */
void __cdecl _lock(int a1)
{
  LPCRITICAL_SECTION *v1; // esi
  struct _RTL_CRITICAL_SECTION *v2; // edi

  v1 = &dword_6205A4F0 + a1;
  if ( !*v1 )
  {
    v2 = (struct _RTL_CRITICAL_SECTION *)malloc(0x18u);
    if ( !v2 )
      _amsg_exit(0x11u);
    _lock(17);
    if ( *v1 )
    {
      sub_62047567(v2);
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
/* 6204B3CF..6204B3E4  21 B */
void __cdecl _unlock(int a1)
{
  LeaveCriticalSection(*(&dword_6205A4F0 + a1));
}

/* ===== nullsub_5 ===== */
/* 6204B3FB..6204B3FC  1 B */
void nullsub_5()
{
  ;
}

/* ===== ?_set_new_handler@@YAP6AHI@ZP6AHI@Z@Z ===== */
/* 6204B3FC..6204B420  36 B */
int (__cdecl *__cdecl _set_new_handler(int (__cdecl *a1)(unsigned int)))(unsigned int)
{
  int v1; // esi

  _lock(9);
  v1 = dword_6205B8A4;
  dword_6205B8A4 = (int)a1;
  _unlock(9);
  return (int (__cdecl *)(unsigned int))v1;
}

/* ===== sub_6204B420 ===== */
/* 6204B420..6204B426  6 B */
int sub_6204B420()
{
  return dword_6205B8A4;
}

/* ===== __callnewh ===== */
/* 6204B426..6204B441  27 B */
int __cdecl _callnewh(size_t Size)
{
  return dword_6205B8A4 && dword_6205B8A4(Size);
}

/* ===== __ioinit ===== */
/* 6204B441..6204B5FD  444 B */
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
  dword_6205BDA0[0] = (int)v0;
  uNumber = 32;
  for ( i = (unsigned int)(v0 + 1152); (unsigned int)v1 < i; i = dword_6205BDA0[0] + 1152 )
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
      v5 = dword_6205BDA4;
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
        v9 = dword_6205BDA0[k >> 5] + 36 * (k & 0x1F);
        *(_DWORD *)v9 = *v18;
        *(_BYTE *)(v9 + 4) = *v4;
      }
      ++v18;
      ++k;
    }
  }
  for ( m = 0; m < 3; ++m )
  {
    v11 = dword_6205BDA0[0] + 36 * m;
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
/* 6204B5FD..6204B651  84 B */
void _ioterm()
{
  LPVOID *v0; // esi
  char *v1; // edi
  struct _RTL_CRITICAL_SECTION *v2; // ebx

  v0 = (LPVOID *)dword_6205BDA0;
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
      sub_62047567(*v0);
      *v0 = 0;
    }
    ++v0;
  }
  while ( (int)v0 < (int)&uNumber );
}

/* ===== __setenvp ===== */
/* 6204B651..6204B70A  185 B */
void _setenvp()
{
  char *v0; // esi
  int v1; // edi
  char **v2; // esi
  const char *i; // edi
  size_t v4; // eax
  size_t v5; // ebp
  char *v6; // eax

  if ( !dword_6205BED0 )
    __initmbctable();
  v0 = dword_6205B7E8;
  v1 = 0;
  while ( *v0 )
  {
    if ( *v0 != 61 )
      ++v1;
    v0 += strlen(v0) + 1;
  }
  v2 = (char **)malloc(4 * v1 + 4);
  dword_6205B818 = v2;
  if ( !v2 )
    _amsg_exit(9u);
  for ( i = dword_6205B7E8; *i; i += v5 )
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
  sub_62047567(dword_6205B7E8);
  dword_6205B7E8 = 0;
  *v2 = 0;
  dword_6205BECC = 1;
}

/* ===== __setargv ===== */
/* 6204B70A..6204B7A3  153 B */
int _setargv()
{
  CHAR *v0; // edi
  char *v1; // esi
  int result; // eax
  int v3; // [esp+Ch] [ebp-8h] BYREF
  int v4; // [esp+10h] [ebp-4h] BYREF

  if ( !dword_6205BED0 )
    __initmbctable();
  GetModuleFileNameA(0, Filename, 0x104u);
  dword_6205B828 = (int)Filename;
  v0 = Filename;
  if ( *(_BYTE *)dword_6205BEDC )
    v0 = (CHAR *)dword_6205BEDC;
  parse_cmdline(v0, 0, 0, &v4, &v3);
  v1 = (char *)malloc(v3 + 4 * v4);
  if ( !v1 )
    _amsg_exit(8u);
  parse_cmdline(v0, v1, &v1[4 * v4], &v4, &v3);
  result = v4 - 1;
  dword_6205B810 = (int)v1;
  dword_6205B80C = v4 - 1;
  return result;
}

/* ===== _parse_cmdline ===== */
/* 6204B7A3..6204B957  436 B */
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
      if ( (byte_6205BC81[v9] & 4) != 0 )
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
      if ( (byte_6205BC81[v10] & 4) != 0 )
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
          if ( (byte_6205BC81[v15] & 4) != 0 )
          {
            *v6++ = v15;
            ++v8;
            ++*a5;
          }
          *v6++ = *v8;
        }
        else if ( (byte_6205BC81[v15] & 4) != 0 )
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
/* 6204B957..6204BA89  306 B */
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
  if ( dword_6205B9AC )
  {
    if ( dword_6205B9AC == 1 )
      goto LABEL_7;
    if ( dword_6205B9AC != 2 )
      return 0;
  }
  else
  {
    EnvironmentStringsW = GetEnvironmentStringsW();
    if ( EnvironmentStringsW )
    {
      dword_6205B9AC = 1;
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
              sub_62047567(lpMem);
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
    dword_6205B9AC = 2;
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
/* 6204BA89..6204BAC2  57 B */
int _FF_MSGBANNER()
{
  int result; // eax

  result = dword_6205B7F0;
  if ( dword_6205B7F0 == 1 || !dword_6205B7F0 && dword_6205B7F4 == 1 )
  {
    _NMSG_WRITE(0xFCu);
    if ( dword_6205B9B0 )
      dword_6205B9B0();
    return _NMSG_WRITE(0xFFu);
  }
  return result;
}

/* ===== __NMSG_WRITE ===== */
/* 6204BAC2..6204BC15  339 B */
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
  result = dword_6205A5D8;
  do
  {
    if ( NumberOfBytesWritten == *result )
      break;
    result += 2;
    ++v1;
  }
  while ( (int)result < (int)dword_6205A668 );
  v3 = 2 * v1;
  if ( NumberOfBytesWritten == dword_6205A5D8[2 * v1] )
  {
    result = (int *)dword_6205B7F0;
    if ( dword_6205B7F0 == 1 || !dword_6205B7F0 && dword_6205B7F4 == 1 )
    {
      v5 = (const char **)&(&off_6205A5DC)[v3];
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
      strcat(Destination, (&off_6205A5DC)[v3]);
      return (int *)__crtMessageBoxA(Destination, "Microsoft Visual C++ Runtime Library", 73744);
    }
  }
  return result;
}

/* ===== _strcpy ===== */
/* 6204BC50..6204BC57  7 B */
char *__cdecl strcpy(char *Destination, const char *Source)
{
  JUMPOUT(0x6204BCC1);
}

/* ===== _strcat ===== */
/* 6204BC60..6204BD40  224 B */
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
/* 6204BD40..6204BDC4  132 B */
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
/* 6204BDC4..6204BE0A  70 B */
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

/* ===== sub_6204BE0A ===== */
/* 6204BE0A..6204BE1B  17 B */
LONG (__stdcall *sub_6204BE0A())(struct _EXCEPTION_POINTERS *ExceptionInfo)
{
  LONG (__stdcall *result)(struct _EXCEPTION_POINTERS *); // eax

  result = SetUnhandledExceptionFilter(__CxxUnhandledExceptionFilter);
  lpfn = result;
  return result;
}

/* ===== sub_6204BE1B ===== */
/* 6204BE1B..6204BE28  13 B */
LPTOP_LEVEL_EXCEPTION_FILTER sub_6204BE1B()
{
  return SetUnhandledExceptionFilter(lpfn);
}

/* ===== ?_ValidateRead@@YAHPBXI@Z ===== */
/* 6204BE28..6204BE44  28 B */
BOOL __cdecl _ValidateRead(void *lp, UINT_PTR ucb)
{
  return !IsBadReadPtr(lp, ucb);
}

/* ===== ?_ValidateWrite@@YAHPAXI@Z ===== */
/* 6204BE44..6204BE60  28 B */
BOOL __cdecl _ValidateWrite(void *lp, UINT_PTR ucb)
{
  return !IsBadWritePtr(lp, ucb);
}

/* ===== ?_ValidateExecute@@YAHP6GHXZ@Z ===== */
/* 6204BE60..6204BE78  24 B */
BOOL __cdecl _ValidateExecute(FARPROC lpfn)
{
  return !IsBadCodePtr(lpfn);
}

/* ===== _abort ===== */
/* 6204BE78..6204BE8F  23 B */
void __cdecl __noreturn abort()
{
  _NMSG_WRITE(0xAu);
  raise(22);
  _exit(3);
}

/* ===== __statusfp ===== */
/* 6204BE8F..6204BEA2  19 B */
unsigned int __cdecl _statusfp()
{
  return _abstract_sw();
}

/* ===== __clearfp ===== */
/* 6204BEA2..6204BEB6  20 B */
unsigned int __cdecl _clearfp()
{
  __asm { fnclex; Clear Exceptions (no wait) }
  return _abstract_sw();
}

/* ===== __control87 ===== */
/* 6204BEB6..6204BEEB  53 B */
unsigned int __cdecl _control87(unsigned int NewValue, unsigned int Mask)
{
  unsigned int v2; // esi

  v2 = Mask & NewValue | ~Mask & _abstract_cw();
  _hw_cw(v2);
  return v2;
}

/* ===== __controlfp ===== */
/* 6204BEEB..6204BF01  22 B */
unsigned int __cdecl _controlfp(unsigned int NewValue, unsigned int Mask)
{
  return _control87(NewValue, Mask & 0xFFF7FFFF);
}

/* ===== __fpreset ===== */
/* 6204BF01..6204BF2C  43 B */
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
/* 6204BF2C..6204BFBE  146 B */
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
/* 6204BFBE..6204C047  137 B */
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
/* 6204C047..6204C07C  53 B */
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

/* ===== __isctype ===== */
/* 6204C07C..6204C0F1  117 B */
int __cdecl _isctype(int C, int Type)
{
  int v2; // ecx
  int v3; // eax
  int result; // eax
  int SrcStr; // [esp+0h] [ebp-4h] BYREF

  SrcStr = v2;
  if ( (unsigned int)(C + 1) <= 0x100 )
  {
    v3 = *((unsigned __int16 *)off_6205A67C + C);
    return Type & v3;
  }
  if ( *((char *)off_6205A67C + 2 * BYTE1(C) + 1) >= 0 )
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

/* ===== __tolower ===== */
/* 6204C0F1..6204C0F9  8 B */
int __cdecl _tolower(int C)
{
  return C + 32;
}

/* ===== _tolower ===== */
/* 6204C0F9..6204C168  111 B */
int __cdecl tolower(int C)
{
  int v1; // ebx
  int result; // eax
  int Ca; // [esp+8h] [ebp+4h]

  v1 = 0;
  if ( dword_6205B9F4 )
  {
    InterlockedIncrement(&dword_6205BB60);
    if ( dword_6205BB5C )
    {
      InterlockedDecrement(&dword_6205BB60);
      _lock(19);
      v1 = 1;
    }
    Ca = tolower_0(C);
    if ( v1 )
      _unlock(19);
    else
      InterlockedDecrement(&dword_6205BB60);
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
/* 6204C168..6204C233  203 B */
int __cdecl tolower_0(int C)
{
  int result; // eax
  int v2; // ebx
  int v3; // eax
  int v4; // eax
  int v5; // eax
  CHAR DestStr[4]; // [esp+Ch] [ebp-4h] BYREF

  if ( dword_6205B9F4 )
  {
    v2 = C;
    if ( (C >= 256 || (dword_6205A670 <= 1 ? (v3 = *((_BYTE *)off_6205A67C + 2 * C) & 1) : (v3 = _isctype(C, 1)), v3))
      && (*((char *)off_6205A67C + 2 * BYTE1(v2) + 1) >= 0
        ? (LOWORD(C) = (unsigned __int8)v2, v4 = 1)
        : (LOBYTE(C) = BYTE1(v2), *(_WORD *)((char *)&C + 1) = (unsigned __int8)v2, v4 = 2),
          (v5 = __crtLCMapStringA(dword_6205B9F4, 0x100u, (LPCSTR)&C, v4, DestStr, 3, 0, 1)) != 0) )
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
/* 6204C233..6204C27C  73 B */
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
/* 6204C27C..6204C2D2  86 B */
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
/* 6204C2D2..6204C35E  140 B */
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
/* 6204C35E..6204C379  27 B */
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
/* 6204C379..6204C385  12 B */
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
/* 6204C385..6204C3A0  27 B */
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
/* 6204C3A0..6204C42D  141 B */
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
/* 6204C42D..6204C599  364 B */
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

/* ===== sub_6204C599 ===== */
/* 6204C599..6204C5AF  22 B */
int __cdecl sub_6204C599(unsigned __int16 *a1, unsigned int *a2)
{
  return _ld12cvt(a1, a2, dword_6205A888);
}

/* ===== sub_6204C5AF ===== */
/* 6204C5AF..6204C5C5  22 B */
int __cdecl sub_6204C5AF(unsigned __int16 *a1, unsigned int *a2)
{
  return _ld12cvt(a1, a2, dword_6205A8A0);
}

/* ===== __ld12told ===== */
/* 6204C5C5..6204C63F  122 B */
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

/* ===== sub_6204C63F ===== */
/* 6204C63F..6204C66C  45 B */
int __cdecl sub_6204C63F(unsigned int *a1, int a2)
{
  unsigned __int16 v3[6]; // [esp+0h] [ebp-Ch] BYREF

  __strgtold12(v3, &a2, a2, 0, 0, 0, 0);
  return sub_6204C599(v3, a1);
}

/* ===== __atoldbl ===== */
/* 6204C66C..6204C69A  46 B */
int __cdecl _atoldbl(_LDOUBLE *Result, char *String)
{
  unsigned __int16 v3[6]; // [esp+0h] [ebp-Ch] BYREF

  __strgtold12(v3, &String, String, 1, 0, 0, 0);
  return _ld12told(v3, (int)Result);
}

/* ===== sub_6204C69A ===== */
/* 6204C69A..6204C6C7  45 B */
int __cdecl sub_6204C69A(unsigned int *a1, int a2)
{
  unsigned __int16 v3[6]; // [esp+0h] [ebp-Ch] BYREF

  __strgtold12(v3, &a2, a2, 0, 0, 0, 0);
  return sub_6204C5AF(v3, a1);
}

/* ===== __fptostr ===== */
/* 6204C6C7..6204C73E  119 B */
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
/* 6204C73E..6204C79A  92 B */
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
/* 6204C79A..6204C850  182 B */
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

/* ===== _memset ===== */
/* 6204C850..6204C8A8  88 B */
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

/* ===== __fptrap ===== */
/* 6204C8A8..6204C8AF  7 B */
void __noreturn _fptrap()
{
  _amsg_exit(2u);
}

/* ===== _strtol ===== */
/* 6204C8B1..6204C8C8  23 B */
int __cdecl strtol(const char *String, char **EndPtr, int Radix)
{
  return strtoxl(String, EndPtr, Radix, 0);
}

/* ===== _strtoxl ===== */
/* 6204C8C8..6204CACD  517 B */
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
  for ( i = a1 + 1; dword_6205A670 <= 1 ? *((_BYTE *)off_6205A67C + 2 * v4) & 8 : _isctype(v4, 8); ++i )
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
          if ( dword_6205A670 <= 1 )
            v7 = *((_BYTE *)off_6205A67C + 2 * v4) & 4;
          else
            v7 = _isctype(v4, 4);
          if ( v7 )
          {
            v8 = (char)v4 - 48;
          }
          else
          {
            if ( dword_6205A670 <= 1 )
              v9 = *((_WORD *)off_6205A67C + v4) & 0x103;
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

/* ===== _strchr ===== */
/* 6204CB00..6204CBBC  188 B */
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
/* 6204CBC0..6204CC40  128 B */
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
    JUMPOUT(0x6204CB06);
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
/* 6204CC40..6204CC78  56 B */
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

/* ===== __alloca_probe ===== */
/* 6204CC80..6204CCAF  47 B */
void __usercall _alloca_probe(unsigned int a1@<eax>, char a2)
{
  char *i; // ecx

  for ( i = &a2; a1 >= 0x1000; a1 -= 4096 )
    i -= 4096;
  __asm { retn; Return Near from Procedure }
}

/* ===== __setmbcp ===== */
/* 6204CCAF..6204CE5C  429 B */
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
  v5 = &dword_6205A8C8;
  do
  {
    if ( *v5 == v2 )
    {
      v21 = 0;
      memset(&byte_6205BC80, 0, 0x100u);
      v9 = 12 * v4;
      LOBYTE(dword_6205BC84[63]) = 0;
      v10 = &dword_6205A8D8[12 * v4];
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
            v15 = byte_6205A8C0[v21];
            do
              byte_6205BC81[v13++] |= v15;
            while ( v13 <= v14 );
          }
        }
        ++v21;
        v10 += 2;
      }
      while ( v21 < 4 );
      dword_6205BB7C = 1;
      ::CodePage = CodePagea;
      v16 = CPtoLCID(CodePagea);
      v17 = &dword_6205A8CC[v9];
      dword_6205BB70[0] = *v17++;
      dword_6205BB70[1] = *v17;
      dword_6205BD84 = v16;
      dword_6205BB70[2] = v17[1];
      goto LABEL_32;
    }
    v5 += 12;
    ++v4;
  }
  while ( (int)v5 < (int)dword_6205A9B8 );
  if ( GetCPInfo(v2, &CPInfo) )
  {
    dword_6205BD84 = 0;
    memset(&byte_6205BC80, 0, 0x100u);
    LOBYTE(dword_6205BC84[63]) = 0;
    ::CodePage = v2;
    if ( CPInfo.MaxCharSize <= 1 )
    {
      dword_6205BB7C = 0;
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
            byte_6205BC81[j] |= 4u;
          v6 += 2;
        }
        while ( *(v6 - 1) );
      }
      for ( k = 1; k < 0xFF; ++k )
        byte_6205BC81[k] |= 8u;
      dword_6205BD84 = CPtoLCID(v2);
      dword_6205BB7C = 1;
    }
    dword_6205BB70[0] = 0;
    dword_6205BB70[1] = 0;
    dword_6205BB70[2] = 0;
    goto LABEL_32;
  }
  if ( dword_6205B9B8 )
    goto LABEL_31;
  v3 = -1;
LABEL_34:
  _unlock(25);
  return v3;
}

/* ===== _getSystemCP ===== */
/* 6204CE5C..6204CEA6  74 B */
UINT __cdecl getSystemCP(UINT a1)
{
  UINT result; // eax

  result = a1;
  dword_6205B9B8 = 0;
  switch ( a1 )
  {
    case 0xFFFFFFFE:
      dword_6205B9B8 = 1;
      return GetOEMCP();
    case 0xFFFFFFFD:
      dword_6205B9B8 = 1;
      return GetACP();
    case 0xFFFFFFFC:
      result = dword_6205BA04;
      dword_6205B9B8 = 1;
      break;
  }
  return result;
}

/* ===== _CPtoLCID ===== */
/* 6204CEA6..6204CED9  51 B */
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
/* 6204CED9..6204CF02  41 B */
int setSBCS()
{
  int result; // eax

  memset(&byte_6205BC80, 0, 0x100u);
  LOBYTE(dword_6205BC84[63]) = 0;
  result = 0;
  CodePage = 0;
  dword_6205BB7C = 0;
  dword_6205BD84 = 0;
  dword_6205BB70[0] = 0;
  dword_6205BB70[1] = 0;
  dword_6205BB70[2] = 0;
  return result;
}

/* ===== _setSBUpLow ===== */
/* 6204CF02..6204D087  389 B */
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
    __crtGetStringTypeA(1u, SrcStr, 256, CharType, CodePage, dword_6205BD84, 0);
    __crtLCMapStringA(dword_6205BD84, 0x100u, SrcStr, 256, DestStr, 256, CodePage, 0);
    __crtLCMapStringA(dword_6205BD84, 0x200u, SrcStr, 256, v9, 256, CodePage, 0);
    result = 0;
    for ( j = CharType; ; ++j )
    {
      if ( (*j & 1) != 0 )
      {
        byte_6205BC81[result] |= 0x10u;
        v6 = DestStr[result];
      }
      else
      {
        if ( (*j & 2) == 0 )
        {
          byte_6205BB80[result] = 0;
          goto LABEL_16;
        }
        byte_6205BC81[result] |= 0x20u;
        v6 = v9[result];
      }
      byte_6205BB80[result] = v6;
LABEL_16:
      if ( ++result >= 0x100 )
        return result;
    }
  }
  for ( result = 0; result < 0x100; ++result )
  {
    if ( result >= 0x41 && result <= 0x5A )
    {
      byte_6205BC81[result] |= 0x10u;
      v7 = result + 32;
LABEL_22:
      byte_6205BB80[result] = v7;
      continue;
    }
    if ( result >= 0x61 && result <= 0x7A )
    {
      byte_6205BC81[result] |= 0x20u;
      v7 = result - 32;
      goto LABEL_22;
    }
    byte_6205BB80[result] = 0;
  }
  return result;
}

/* ===== __getmbcp ===== */
/* 6204D087..6204D097  16 B */
int __cdecl _getmbcp()
{
  return dword_6205BB7C != 0 ? CodePage : 0;
}

/* ===== ___initmbctable ===== */
/* 6204D097..6204D0B3  28 B */
int __initmbctable()
{
  int result; // eax

  if ( !dword_6205BED0 )
  {
    result = _setmbcp(-3);
    dword_6205BED0 = 1;
  }
  return result;
}

/* ===== ___crtMessageBoxA ===== */
/* 6204D0B3..6204D13C  137 B */
int __cdecl __crtMessageBoxA(int a1, int a2, int a3)
{
  int v3; // ebx
  HMODULE LibraryA; // eax
  HMODULE v5; // edi

  v3 = 0;
  if ( !dword_6205B9BC )
  {
    LibraryA = LoadLibraryA("user32.dll");
    v5 = LibraryA;
    if ( !LibraryA )
      return 0;
    dword_6205B9BC = (int (__stdcall *)(_DWORD, _DWORD, _DWORD, _DWORD))GetProcAddress(LibraryA, "MessageBoxA");
    if ( !dword_6205B9BC )
      return 0;
    dword_6205B9C0 = GetProcAddress(v5, "GetActiveWindow");
    dword_6205B9C4 = (int (__stdcall *)(_DWORD))GetProcAddress(v5, "GetLastActivePopup");
  }
  if ( dword_6205B9C0 )
  {
    v3 = dword_6205B9C0();
    if ( v3 )
    {
      if ( dword_6205B9C4 )
        v3 = dword_6205B9C4(v3);
    }
  }
  return dword_6205B9BC(v3, a1, a2, a3);
}

/* ===== _strncpy ===== */
/* 6204D140..6204D23E  254 B */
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
/* 6204D23E..6204D3C0  386 B */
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
    if ( (Signal == 2 || Signal == 21) && !dword_6205B9D8 )
    {
      if ( !SetConsoleCtrlHandler(ctrlevent_capture, 1) )
      {
        LastError = GetLastError();
        *__doserrno() = LastError;
        _unlock(1);
        goto LABEL_28;
      }
      dword_6205B9D8 = 1;
    }
    switch ( Signal )
    {
      case 2:
        v5 = (void (__cdecl *)(int))dword_6205B9C8;
        dword_6205B9C8 = (int)Function;
        break;
      case 15:
        v5 = (void (__cdecl *)(int))dword_6205B9D4;
        dword_6205B9D4 = (int)Function;
        break;
      case 21:
        v5 = (void (__cdecl *)(int))dword_6205B9CC;
        dword_6205B9CC = (int)Function;
        break;
      default:
        v5 = (void (__cdecl *)(int))dword_6205B9D0;
        dword_6205B9D0 = (int)Function;
        break;
    }
    _unlock(1);
    return v5;
  }
  if ( Signal != 8 && Signal != 4 && Signal != 11 )
    goto LABEL_28;
  v2 = _getptd();
  if ( (int *)v2[20] == dword_62058438 )
  {
    v3 = malloc(Size);
    v2[20] = v3;
    if ( !v3 )
    {
LABEL_28:
      *_errno() = 22;
      return (_crt_signal_t)-1;
    }
    memcpy_0(v3, dword_62058438, Size);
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
  while ( v4 < v2[20] + 12 * dword_620584BC );
  return v5;
}

/* ===== _ctrlevent_capture@4 ===== */
/* 6204D3C0..6204D422  98 B */
BOOL __stdcall ctrlevent_capture(DWORD CtrlType)
{
  void (__cdecl *v1)(int); // esi
  int *v2; // eax
  int v3; // edi
  int v5; // [esp-4h] [ebp-10h]

  _lock(1);
  if ( CtrlType )
  {
    v1 = (void (__cdecl *)(int))dword_6205B9CC;
    v2 = &dword_6205B9CC;
    v5 = 21;
  }
  else
  {
    v1 = (void (__cdecl *)(int))dword_6205B9C8;
    v2 = &dword_6205B9C8;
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
/* 6204D422..6204D5A4  386 B */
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
      v2 = (void (__cdecl *)(_DWORD))dword_6205B9C8;
      v3 = &dword_6205B9C8;
      break;
    case 4:
    case 8:
    case 11:
      v4 = _getptd();
      v3 = (int *)(siglookup(Signal, v4[20]) + 8);
      v2 = (void (__cdecl *)(_DWORD))*v3;
      goto LABEL_15;
    case 15:
      v2 = (void (__cdecl *)(_DWORD))dword_6205B9D4;
      v3 = &dword_6205B9D4;
      break;
    case 21:
      v2 = (void (__cdecl *)(_DWORD))dword_6205B9CC;
      v3 = &dword_6205B9CC;
      break;
    case 22:
      v2 = (void (__cdecl *)(_DWORD))dword_6205B9D0;
      v3 = &dword_6205B9D0;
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
      v6 = dword_620584B0;
      if ( dword_620584B0 < dword_620584B0 + dword_620584B4 )
      {
        v7 = 12 * dword_620584B0;
        do
        {
          v7 += 12;
          *(_DWORD *)(v4[20] + v7 - 4) = 0;
          ++v6;
        }
        while ( v6 < dword_620584B0 + dword_620584B4 );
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
/* 6204D5A4..6204D5E1  61 B */
unsigned int __cdecl siglookup(int a1, unsigned int a2)
{
  unsigned int result; // eax

  result = a2;
  if ( *(_DWORD *)(a2 + 4) != a1 )
  {
    do
      result += 12;
    while ( result < a2 + 12 * dword_620584BC && *(_DWORD *)(result + 4) != a1 );
  }
  if ( result >= a2 + 12 * dword_620584BC || *(_DWORD *)(result + 4) != a1 )
    return 0;
  return result;
}

/* ===== ___pxcptinfoptrs ===== */
/* 6204D5EA..6204D5F3  9 B */
void **__cdecl __pxcptinfoptrs()
{
  return (void **)(_getptd() + 21);
}

/* ===== ___crtGetStringTypeA ===== */
/* 6204D5F3..6204D73C  329 B */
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

  v7 = dword_6205B9DC;
  if ( !dword_6205B9DC )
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
    dword_6205B9DC = v7;
  }
  if ( v7 != 2 )
  {
    if ( v7 == 1 )
    {
      if ( !CodePage )
        CodePage = dword_6205BA04;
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
    v8 = dword_6205B9F4;
  return GetStringTypeA(v8, dwInfoType, lpSrcStr, cchSrc, lpCharType);
}

/* ===== _setlocale ===== */
/* 6204D73C..6204D982  582 B */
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
  char Destination[132]; // [esp+8h] [ebp-88h] BYREF
  int v17; // [esp+8Ch] [ebp-4h]
  int Categorya; // [esp+98h] [ebp+8h]
  int Localea; // [esp+9Ch] [ebp+Ch]

  v2 = 0;
  if ( (unsigned int)Category <= 5 )
  {
    _lock(19);
    ++dword_6205BB5C;
    while ( dword_6205BB60 )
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
      all = (&::Destination)[3 * Category];
LABEL_46:
      _unlock(19);
LABEL_47:
      --dword_6205BB5C;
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
          v8 = (const char **)&off_6205AADC;
          while ( strncmp(*v8, v5, v7) || v17 != strlen(*v8) )
          {
            ++Localea;
            v8 += 3;
            if ( (int)v8 > (int)&off_6205AB0C )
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
            strncpy(Destination, v9, v10);
            Destination[v11] = 0;
            if ( _setlocale_set_cat((LPVOID)Localea, Destination) )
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
      all = (char *)_expandlocale((char *)Locale, Destination, 0, 0);
      if ( !all )
        goto LABEL_46;
      v14 = (const char **)&::Destination;
      do
      {
        if ( v14 != (const char **)&::Destination )
        {
          if ( !strcmp(Destination, *v14) || _setlocale_set_cat(v2, Destination) )
            ++Categorya;
          else
            v17 = 0;
        }
        v14 += 3;
        ++v2;
      }
      while ( (int)v14 <= (int)&off_6205AB10 );
      if ( v17 )
      {
        all = (char *)_setlocale_get_all();
        sub_62047567(::Destination);
        ::Destination = 0;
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
/* 6204D982..6204DA9D  283 B */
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
  v4 = &dword_6205B9EC[(_DWORD)lpMem];
  lpMema = (&::Destination)[3 * (_DWORD)lpMem];
  v9 = *v4;
  v11 = (char *)dword_6205BA2C + 6 * (_DWORD)lpMem;
  memcpy_0(v7, v11, 6u);
  v12 = dword_6205BA04;
  (&::Destination)[3 * (_DWORD)lpMem] = strcpy(Destinationa, Str);
  *v4 = Src[0];
  memcpy_0(v11, Src, 6u);
  if ( lpMem == (LPVOID)2 )
    dword_6205BA04 = v8;
  if ( lpMem == (LPVOID)1 )
    dword_6205BA08 = v8;
  if ( (*(&funcs_6204DA53 + 3 * (_DWORD)lpMem))() )
  {
    (&::Destination)[3 * (_DWORD)lpMem] = lpMema;
    sub_62047567(Destinationa);
    *v4 = v9;
    dword_6205BA04 = v12;
    return 0;
  }
  if ( lpMema != (char *)&dword_6205A9C0 )
    sub_62047567(lpMema);
  return (&::Destination)[3 * (_DWORD)lpMem];
}

/* ===== __setlocale_get_all ===== */
/* 6204DA9D..6204DB56  185 B */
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
  v2 = &off_6205AAE0;
  v3 = (const char **)&off_6205AAE0;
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
  while ( (int)v2 < (int)&off_6205AB10 );
  if ( !v1 )
    return Destination;
  sub_62047567(Destination);
  Destination = 0;
  return (char *)off_6205AAEC;
}

/* ===== __expandlocale ===== */
/* 6204DB56..6204DC6E  280 B */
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
    if ( __lc_strtolc(Source, Str2) || !__get_qualified_locale(Source, &dword_6205B9E0, Source) )
      return 0;
    dword_6205B9E8 = (unsigned __int16)word_6205B9E4;
    __lc_lctostr(Str1, Source);
    if ( *Str2 )
      strcpy(aC, Str2);
    else
      strcpy(aC, Str1);
  }
  if ( a3 )
    memcpy_0(a3, &dword_6205B9E0, 6u);
  if ( a4 )
    memcpy_0(a4, &dword_6205B9E8, sizeof(_DWORD));
  strcpy(Destination, Str1);
  return Str1;
}

/* ===== sub_6204DC6E ===== */
/* 6204DC6E..6204DC71  3 B */
int sub_6204DC6E()
{
  return 0;
}

/* ===== __strcats ===== */
/* 6204DC71..6204DC96  37 B */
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
/* 6204DC96..6204DD62  204 B */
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
/* 6204DD62..6204DDB5  83 B */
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
/* 6204DDB5..6204DFD9  548 B */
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

  if ( !dword_6205BA0C )
  {
    if ( LCMapStringW(0, 0x100u, &String2, 1, 0, 0) )
    {
      dword_6205BA0C = 1;
    }
    else
    {
      if ( !LCMapStringA(0, 0x100u, String1, 1, 0, 0) )
        return 0;
      dword_6205BA0C = 2;
    }
  }
  if ( cchSrc > 0 )
    cchSrc = strncnt(lpSrcStr, cchSrc);
  if ( dword_6205BA0C == 2 )
    return LCMapStringA(Locale, dwMapFlags, lpSrcStr, cchSrc, lpDestStr, cchDest);
  if ( dword_6205BA0C != 1 )
    return 0;
  if ( !CodePage )
    CodePage = dword_6205BA04;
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
/* 6204DFD9..6204E004  43 B */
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

/* ===== ___addl ===== */
/* 6204E004..6204E025  33 B */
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
/* 6204E025..6204E083  94 B */
int __cdecl __add_12(unsigned int *a1, unsigned int *a2)
{
  if ( __addl(*a1, *a2, a1) && __addl(a1[1], 1u, a1 + 1) )
    ++a1[2];
  if ( __addl(a1[1], a2[1], a1 + 1) )
    ++a1[2];
  return __addl(a1[2], a2[2], a1 + 2);
}

/* ===== ___shl_12 ===== */
/* 6204E083..6204E0B1  46 B */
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
/* 6204E0B1..6204E0DE  45 B */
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
/* 6204E0DE..6204E1A5  199 B */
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
/* 6204E1A5..6204E646  1185 B */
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
        if ( v10 == byte_6205A674 )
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
        if ( v10 == byte_6205A674 )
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
          if ( v10 == byte_6205A674 )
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
        while ( dword_6205A670 <= 1
              ? *((_BYTE *)off_6205A67C + 2 * (unsigned __int8)v10) & 4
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
        if ( v10 != byte_6205A674 )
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
        while ( dword_6205A670 <= 1
              ? *((_BYTE *)off_6205A67C + 2 * (unsigned __int8)v10) & 4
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
        if ( dword_6205A670 <= 1 )
          v15 = *((_BYTE *)off_6205A67C + 2 * (unsigned __int8)v10) & 4;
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
          if ( dword_6205A670 <= 1 )
            v18 = *((_BYTE *)off_6205A67C + 2 * (unsigned __int8)v10) & 4;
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
        while ( dword_6205A670 <= 1
              ? *((_BYTE *)off_6205A67C + 2 * (unsigned __int8)v10) & 4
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
/* 6204E676..6204E6B2  60 B */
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
/* 6204E6B2..6204E945  659 B */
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

/* ===== __toupper ===== */
/* 6204E945..6204E94D  8 B */
int __cdecl _toupper(int C)
{
  return C - 32;
}

/* ===== _toupper ===== */
/* 6204E94D..6204E9BC  111 B */
int __cdecl toupper(int C)
{
  int v1; // ebx
  int result; // eax
  int Ca; // [esp+8h] [ebp+4h]

  v1 = 0;
  if ( dword_6205B9F4 )
  {
    InterlockedIncrement(&dword_6205BB60);
    if ( dword_6205BB5C )
    {
      InterlockedDecrement(&dword_6205BB60);
      _lock(19);
      v1 = 1;
    }
    Ca = toupper_0(C);
    if ( v1 )
      _unlock(19);
    else
      InterlockedDecrement(&dword_6205BB60);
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
/* 6204E9BC..6204EA88  204 B */
int __cdecl toupper_0(int C)
{
  int result; // eax
  int v2; // ebx
  int v3; // eax
  int v4; // eax
  CHAR DestStr[4]; // [esp+4h] [ebp-4h] BYREF

  if ( dword_6205B9F4 )
  {
    v2 = C;
    if ( (C >= 256 || (dword_6205A670 <= 1 ? (v3 = *((_BYTE *)off_6205A67C + 2 * C) & 2) : (v3 = _isctype(C, 2)), v3))
      && (*((char *)off_6205A67C + 2 * BYTE1(v2) + 1) >= 0
        ? (LOWORD(C) = (unsigned __int8)v2,
           v4 = __crtLCMapStringA(dword_6205B9F4, 0x200u, (LPCSTR)&C, 1, DestStr, 3, 0, 1))
        : (LOBYTE(C) = BYTE1(v2),
           *(_WORD *)((char *)&C + 1) = (unsigned __int8)v2,
           v4 = __crtLCMapStringA(dword_6205B9F4, 0x200u, (LPCSTR)&C, 2, DestStr, 3, 0, 1)),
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

/* ===== ___init_time ===== */
/* 6204EA88..6204EB19  145 B */
int __init_time()
{
  int v0; // eax
  void *v1; // esi

  if ( dword_6205BA00 )
  {
    v0 = sub_62048F07(1, 172);
    v1 = (void *)v0;
    if ( !v0 )
      return 1;
    if ( _get_lc_time(v0) )
    {
      _free_lc_time(v1);
      sub_62047567(v1);
      return 1;
    }
    Src = v1;
    _free_lc_time(dword_6205BA10);
    sub_62047567(dword_6205BA10);
    dword_6205BA10 = v1;
  }
  else
  {
    Src = off_6205B2A0;
    _free_lc_time(dword_6205BA10);
    sub_62047567(dword_6205BA10);
    dword_6205BA10 = 0;
  }
  return 0;
}

/* ===== __get_lc_time ===== */
/* 6204EB19..6204EE67  846 B */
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

  Locale = (unsigned __int16)word_6205BA4A;
  v44 = (unsigned __int16)word_6205BA4C;
  if ( !a1 )
    return -1;
  v2 = __getlocaleinfo(1, (unsigned __int16)word_6205BA4A, 0x31u, a1 + 4);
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
/* 6204EE67..6204EFF7  400 B */
void __cdecl _free_lc_time(LPVOID *a1)
{
  if ( a1 )
  {
    sub_62047567(a1[1]);
    sub_62047567(a1[2]);
    sub_62047567(a1[3]);
    sub_62047567(a1[4]);
    sub_62047567(a1[5]);
    sub_62047567(a1[6]);
    sub_62047567(*a1);
    sub_62047567(a1[8]);
    sub_62047567(a1[9]);
    sub_62047567(a1[10]);
    sub_62047567(a1[11]);
    sub_62047567(a1[12]);
    sub_62047567(a1[13]);
    sub_62047567(a1[7]);
    sub_62047567(a1[14]);
    sub_62047567(a1[15]);
    sub_62047567(a1[16]);
    sub_62047567(a1[17]);
    sub_62047567(a1[18]);
    sub_62047567(a1[19]);
    sub_62047567(a1[20]);
    sub_62047567(a1[21]);
    sub_62047567(a1[22]);
    sub_62047567(a1[23]);
    sub_62047567(a1[24]);
    sub_62047567(a1[25]);
    sub_62047567(a1[26]);
    sub_62047567(a1[27]);
    sub_62047567(a1[28]);
    sub_62047567(a1[29]);
    sub_62047567(a1[30]);
    sub_62047567(a1[31]);
    sub_62047567(a1[32]);
    sub_62047567(a1[33]);
    sub_62047567(a1[34]);
    sub_62047567(a1[35]);
    sub_62047567(a1[36]);
    sub_62047567(a1[37]);
    sub_62047567(a1[38]);
    sub_62047567(a1[39]);
    sub_62047567(a1[40]);
    sub_62047567(a1[41]);
    sub_62047567(a1[42]);
  }
}

/* ===== ___init_numeric ===== */
/* 6204EFF7..6204F1CC  469 B */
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

  v0 = (unsigned __int16)word_6205BA46;
  if ( dword_6205B9FC )
  {
    v1 = __getlocaleinfo(1, (unsigned __int16)word_6205BA46, 0xEu, (int)&dword_6205BA14);
    v2 = __getlocaleinfo(1, v0, 0xFu, (int)&dword_6205BA18) | v1;
    v3 = __getlocaleinfo(1, v0, 0x10u, (int)&dword_6205BA1C) | v2;
    fix_grouping(dword_6205BA1C);
    if ( v3 )
    {
      sub_62047567(dword_6205BA14);
      sub_62047567(dword_6205BA18);
      sub_62047567(dword_6205BA1C);
      dword_6205BA14 = 0;
      dword_6205BA18 = 0;
      dword_6205BA1C = 0;
      return -1;
    }
    if ( *off_6205B388 != (int (*)[2])dword_6205B350 )
    {
      sub_62047567(*off_6205B388);
      sub_62047567(off_6205B388[1]);
      sub_62047567(off_6205B388[2]);
    }
    *off_6205B388 = (int (*)[2])dword_6205BA14;
    off_6205B388[1] = (int (*)[2])dword_6205BA18;
    off_6205B388[2] = (int (*)[2])dword_6205BA1C;
    v5 = *(_BYTE *)*off_6205B388;
    dword_6205A678 = 1;
    byte_6205A674 = v5;
  }
  else
  {
    sub_62047567(dword_6205BA14);
    sub_62047567(dword_6205BA18);
    sub_62047567(dword_6205BA1C);
    dword_6205BA14 = 0;
    dword_6205BA18 = 0;
    dword_6205BA1C = 0;
    *off_6205B388 = (int (*)[2])malloc(2u);
    if ( !*off_6205B388 )
      return -1;
    strcpy((char *)*off_6205B388, ".");
    off_6205B388[1] = (int (*)[2])malloc(2u);
    v6 = (int *)off_6205B388[1];
    if ( !v6 )
      return -1;
    *(_BYTE *)v6 = 0;
    off_6205B388[2] = (int (*)[2])malloc(2u);
    v7 = (int *)off_6205B388[2];
    if ( !v7 )
      return -1;
    *(_BYTE *)v7 = 0;
    v8 = *(_BYTE *)*off_6205B388;
    dword_6205A678 = 1;
    byte_6205A674 = v8;
  }
  return 0;
}

/* ===== _fix_grouping ===== */
/* 6204F1CC..6204F203  55 B */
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
/* 6204F203..6204F2CE  203 B */
int __init_monetary()
{
  int v0; // eax
  _DWORD *v1; // esi

  if ( dword_6205B9F8 )
  {
    v0 = sub_62048F07(1, 48);
    v1 = (_DWORD *)v0;
    if ( !v0 )
      return 1;
    if ( _get_lc_lconv(v0) )
    {
      _free_lc_lconv(v1);
      sub_62047567(v1);
      return 1;
    }
    *v1 = *off_6205B388;
    v1[1] = off_6205B388[1];
    v1[2] = off_6205B388[2];
    off_6205B388 = (int (**)[2])v1;
    _free_lc_lconv(dword_6205BA20);
    sub_62047567(dword_6205BA20);
    dword_6205BA20 = v1;
  }
  else
  {
    off_6205B358 = *off_6205B388;
    off_6205B35C[0] = (int *)off_6205B388[1];
    off_6205B360[0] = (int *)off_6205B388[2];
    off_6205B388 = &off_6205B358;
    _free_lc_lconv(dword_6205BA20);
    sub_62047567(dword_6205BA20);
    dword_6205BA20 = 0;
  }
  return 0;
}

/* ===== __get_lc_lconv ===== */
/* 6204F2CE..6204F3F0  290 B */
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

  v1 = (unsigned __int16)word_6205BA40;
  if ( !a1 )
    return -1;
  v3 = __getlocaleinfo(1, (unsigned __int16)word_6205BA40, 0x15u, a1 + 12);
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
/* 6204F3F0..6204F427  55 B */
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
/* 6204F427..6204F475  78 B */
void __cdecl _free_lc_lconv(LPVOID *a1)
{
  if ( a1 )
  {
    if ( a1[3] != &dword_6205BA7C )
    {
      sub_62047567(a1[3]);
      sub_62047567(a1[4]);
      sub_62047567(a1[5]);
      sub_62047567(a1[6]);
      sub_62047567(a1[7]);
      sub_62047567(a1[8]);
      sub_62047567(a1[9]);
    }
  }
}

/* ===== ___init_ctype ===== */
/* 6204F475..6204F6BA  581 B */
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
  if ( dword_6205B9F4 )
  {
    if ( !dword_6205BA04 && __getlocaleinfo(0, (unsigned __int16)word_6205BA38, 0x1004u, (int)&dword_6205BA04) )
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
    if ( !GetCPInfo(dword_6205BA04, &CPInfo) || CPInfo.MaxCharSize > 2 )
      goto LABEL_38;
    dword_6205A670 = LOWORD(CPInfo.MaxCharSize);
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
      if ( dword_6205A670 > 1 && CPInfo.LeadByte[0] )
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
      off_6205A680 = v9;
      off_6205A67C = (char *)lpMem + 2;
      if ( dword_6205BA24 )
        sub_62047567(dword_6205BA24);
      dword_6205BA24 = lpMem;
      if ( dword_6205BA28 )
        sub_62047567(dword_6205BA28);
      dword_6205BA28 = v16;
    }
    else
    {
LABEL_38:
      sub_62047567(lpMem);
      sub_62047567(v16);
      v0 = 1;
    }
    sub_62047567((LPVOID)lpSrcStr);
    sub_62047567((LPVOID)v17);
    return v0;
  }
  else
  {
    off_6205A67C = &_ctype[1];
    off_6205A680 = &_ctype[1];
    sub_62047567(dword_6205BA24);
    sub_62047567(dword_6205BA28);
    dword_6205BA24 = 0;
    dword_6205BA28 = 0;
    return 0;
  }
}

/* ===== sub_6204F6BA ===== */
/* 6204F6BA..6204F6BD  3 B */
int sub_6204F6BA()
{
  return 0;
}

/* ===== _strcspn ===== */
/* 6204F6C0..6204F6FE  62 B */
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
/* 6204F700..6204F73A  58 B */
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
/* 6204F73A..6204F8B7  381 B */
int __cdecl __get_qualified_locale(char *a1, _WORD *a2, int a3)
{
  char *v3; // eax
  int v4; // edi

  if ( !dword_6205BA70 )
  {
    if ( IsThisWindowsNT() )
      dword_6205BA70 = (int (__stdcall *)(_DWORD, _DWORD, _DWORD, _DWORD))GetLocaleInfoA;
    else
      dword_6205BA70 = (int (__stdcall *)(_DWORD, _DWORD, _DWORD, _DWORD))crtGetLocaleInfoA;
  }
  if ( !a1 )
    goto LABEL_20;
  dword_6205BA60 = a1;
  if ( *a1 )
    TranslateName(&off_6205B090, 64, &dword_6205BA60);
  v3 = a1 + 64;
  dword_6205BA64 = a1 + 64;
  if ( a1 != (char *)-64 && *v3 )
  {
    TranslateName(&off_6205AFD8, 22, &dword_6205BA64);
    v3 = dword_6205BA64;
  }
  dword_6205BA68 = 0;
  if ( !dword_6205BA60 || !*dword_6205BA60 )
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
  if ( dword_6205BA68 )
  {
    v4 = ProcessCodePage(a1 + 128);
    if ( v4 )
    {
      if ( IsValidCodePage((unsigned __int16)v4) && IsValidLocale(Locale, 1u) )
      {
        if ( a2 )
        {
          *a2 = Locale;
          a2[1] = dword_6205BA6C;
          a2[2] = v4;
        }
        if ( !a3 )
          return 1;
        if ( dword_6205BA70(Locale, 4097, a3, 64) && dword_6205BA70(dword_6205BA6C, 4098, a3 + 64, 64) )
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
/* 6204F8B7..6204F90F  88 B */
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
/* 6204F90F..6204F996  135 B */
int GetLcidFromLangCountry()
{
  size_t v0; // eax
  int result; // eax

  dword_6205BA5C = strlen(dword_6205BA60) == 3;
  v0 = strlen(dword_6205BA64);
  Locale = 0;
  dword_6205BA54 = v0 == 3;
  if ( dword_6205BA5C )
    MaxCount = 2;
  else
    MaxCount = GetPrimaryLen(dword_6205BA60);
  EnumSystemLocalesA(LangCountryEnumProc, 1u);
  result = dword_6205BA68;
  if ( (dword_6205BA68 & 0x100) == 0 || (dword_6205BA68 & 0x200) == 0 || (dword_6205BA68 & 7) == 0 )
    dword_6205BA68 = 0;
  return result;
}

/* ===== _LangCountryEnumProc@4 ===== */
/* 6204F996..6204FB9A  516 B */
BOOL __stdcall LangCountryEnumProc(LPSTR a1)
{
  int v1; // esi
  int v2; // eax
  int v4; // eax
  char String2[120]; // [esp+Ch] [ebp-78h] BYREF

  v1 = LcidFromHexString(a1);
  v2 = -(dword_6205BA54 != 0);
  LOWORD(v2) = v2 & 0xF005;
  if ( !dword_6205BA70(v1, v2 + 4098, String2, 120) )
    goto LABEL_17;
  if ( !_strcmpi(dword_6205BA64, String2) )
  {
    if ( !dword_6205BA70(v1, dword_6205BA5C != 0 ? 3 : 4097, String2, 120) )
    {
LABEL_17:
      dword_6205BA68 = 0;
      return 1;
    }
    if ( !_strcmpi(dword_6205BA60, String2) )
    {
      LOWORD(dword_6205BA68) = dword_6205BA68 | 0x304;
      dword_6205BA6C = v1;
LABEL_6:
      Locale = v1;
      goto LABEL_15;
    }
    if ( (dword_6205BA68 & 2) == 0 )
    {
      if ( MaxCount && !_strnicmp(dword_6205BA60, String2, MaxCount) )
      {
        dword_6205BA68 |= 2u;
        dword_6205BA6C = v1;
        if ( strlen(dword_6205BA60) == MaxCount )
          goto LABEL_6;
      }
      else if ( (dword_6205BA68 & 1) == 0 && TestDefaultCountry(v1) )
      {
        dword_6205BA68 |= 1u;
        dword_6205BA6C = v1;
      }
    }
  }
LABEL_15:
  if ( (dword_6205BA68 & 0x300) != 0x300 )
  {
    if ( !dword_6205BA70(v1, dword_6205BA5C != 0 ? 3 : 4097, String2, 120) )
      goto LABEL_17;
    if ( _strcmpi(dword_6205BA60, String2) )
    {
      if ( dword_6205BA5C || !MaxCount || _strnicmp(dword_6205BA60, String2, MaxCount) )
        return ((unsigned int)~dword_6205BA68 >> 2) & 1;
      v4 = TestDefaultLanguage(v1, 0);
    }
    else
    {
      BYTE1(dword_6205BA68) |= 2u;
      if ( dword_6205BA5C || !MaxCount || strlen(dword_6205BA60) != MaxCount )
        goto LABEL_28;
      v4 = TestDefaultLanguage(v1, 1);
    }
    if ( v4 )
    {
LABEL_28:
      BYTE1(dword_6205BA68) |= 1u;
      if ( !Locale )
        Locale = v1;
    }
  }
  return ((unsigned int)~dword_6205BA68 >> 2) & 1;
}

/* ===== _GetLcidFromLanguage ===== */
/* 6204FB9A..6204FBF0  86 B */
BOOL GetLcidFromLanguage()
{
  size_t v0; // eax
  BOOL result; // eax

  v0 = strlen(dword_6205BA60);
  dword_6205BA5C = v0 == 3;
  if ( v0 == 3 )
    MaxCount = 2;
  else
    MaxCount = GetPrimaryLen(dword_6205BA60);
  result = EnumSystemLocalesA(LanguageEnumProc, 1u);
  if ( (dword_6205BA68 & 4) == 0 )
    dword_6205BA68 = 0;
  return result;
}

/* ===== _LanguageEnumProc@4 ===== */
/* 6204FBF0..6204FCAD  189 B */
BOOL __stdcall LanguageEnumProc(LPSTR a1)
{
  int v1; // esi
  int v2; // eax
  int v4; // eax
  char String2[120]; // [esp+4h] [ebp-78h] BYREF

  v1 = LcidFromHexString(a1);
  v2 = -(dword_6205BA5C != 0);
  LOWORD(v2) = v2 & 0xF002;
  if ( !dword_6205BA70(v1, v2 + 4097, String2, 120) )
  {
    dword_6205BA68 = 0;
    return 1;
  }
  if ( _strcmpi(dword_6205BA60, String2) )
  {
    if ( dword_6205BA5C || !MaxCount || _strnicmp(dword_6205BA60, String2, MaxCount) )
      return ((unsigned int)~dword_6205BA68 >> 2) & 1;
    v4 = TestDefaultLanguage(v1, 0);
  }
  else
  {
    if ( dword_6205BA5C )
    {
LABEL_11:
      dword_6205BA68 |= 4u;
      dword_6205BA6C = v1;
      Locale = v1;
      return ((unsigned int)~dword_6205BA68 >> 2) & 1;
    }
    v4 = TestDefaultLanguage(v1, 1);
  }
  if ( v4 )
    goto LABEL_11;
  return ((unsigned int)~dword_6205BA68 >> 2) & 1;
}

/* ===== _GetLcidFromCountry ===== */
/* 6204FCAD..6204FCE4  55 B */
BOOL GetLcidFromCountry()
{
  BOOL result; // eax

  dword_6205BA54 = strlen(dword_6205BA64) == 3;
  result = EnumSystemLocalesA(CountryEnumProc, 1u);
  if ( (dword_6205BA68 & 4) == 0 )
    dword_6205BA68 = 0;
  return result;
}

/* ===== _CountryEnumProc@4 ===== */
/* 6204FCE4..6204FD6A  134 B */
unsigned int __stdcall CountryEnumProc(LPSTR a1)
{
  int v1; // esi
  int v2; // eax
  char String2[120]; // [esp+4h] [ebp-78h] BYREF

  v1 = LcidFromHexString(a1);
  v2 = -(dword_6205BA54 != 0);
  LOWORD(v2) = v2 & 0xF005;
  if ( dword_6205BA70(v1, v2 + 4098, String2, 120) )
  {
    if ( !_strcmpi(dword_6205BA64, String2) )
    {
      if ( TestDefaultCountry(v1) )
      {
        dword_6205BA68 |= 4u;
        dword_6205BA6C = v1;
        Locale = v1;
      }
    }
    return ((unsigned int)~dword_6205BA68 >> 2) & 1;
  }
  else
  {
    dword_6205BA68 = 0;
    return 1;
  }
}

/* ===== _GetLcidFromDefault ===== */
/* 6204FD6A..6204FD84  26 B */
LCID GetLcidFromDefault()
{
  LCID result; // eax

  LOWORD(dword_6205BA68) = dword_6205BA68 | 0x104;
  result = GetUserDefaultLCID();
  dword_6205BA6C = result;
  Locale = result;
  return result;
}

/* ===== _ProcessCodePage ===== */
/* 6204FD84..6204FDEA  102 B */
int __cdecl ProcessCodePage(char *Str1)
{
  const char *v1; // esi
  int result; // eax
  _BYTE v3[8]; // [esp+4h] [ebp-8h] BYREF

  v1 = Str1;
  if ( Str1 && *Str1 && strcmp(Str1, "ACP") )
  {
    if ( strcmp(Str1, "OCP") )
      return atol(v1);
    result = dword_6205BA70(dword_6205BA6C, 11, v3, 8);
  }
  else
  {
    result = dword_6205BA70(dword_6205BA6C, 4100, v3, 8);
  }
  if ( !result )
    return result;
  v1 = v3;
  return atol(v1);
}

/* ===== _TestDefaultCountry ===== */
/* 6204FDEA..6204FE09  31 B */
int __cdecl TestDefaultCountry(__int16 a1)
{
  int *v1; // eax

  v1 = dword_6205AFC4;
  while ( a1 != *(_WORD *)v1 )
  {
    v1 = (int *)((char *)v1 + 2);
    if ( (int)v1 >= (int)&off_6205AFD8 )
      return 1;
  }
  return 0;
}

/* ===== _TestDefaultLanguage ===== */
/* 6204FE09..6204FE6B  98 B */
BOOL __cdecl TestDefaultLanguage(int a1, int a2)
{
  int v2; // eax
  int PrimaryLen; // esi
  BOOL result; // eax
  _BYTE v5[120]; // [esp+0h] [ebp-78h] BYREF

  v2 = a1 & 0x3FF;
  BYTE1(v2) |= 4u;
  result = 0;
  if ( dword_6205BA70(v2, 1, v5, 120) )
  {
    if ( a1 == LcidFromHexString(v5) )
      return 1;
    if ( !a2 )
      return 1;
    PrimaryLen = GetPrimaryLen(dword_6205BA60);
    if ( PrimaryLen != strlen(dword_6205BA60) )
      return 1;
  }
  return result;
}

/* ===== _IsThisWindowsNT ===== */
/* 6204FE6B..6204FEA1  54 B */
BOOL IsThisWindowsNT()
{
  struct _OSVERSIONINFOA VersionInformation; // [esp+0h] [ebp-94h] BYREF

  VersionInformation.dwOSVersionInfoSize = 148;
  return GetVersionExA(&VersionInformation) && VersionInformation.dwPlatformId == 2;
}

/* ===== _crtGetLocaleInfoA@16 ===== */
/* 6204FEA1..6204FF87  230 B */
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
    v7 = dword_6205AB20[11 * v6];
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
      v9 = (const char *)&dword_6205AB30[11 * v6];
      break;
    case 7u:
      v9 = (const char *)&dword_6205AB38[11 * v6];
      break;
    case 0xBu:
      v9 = (const char *)&dword_6205AB3C[11 * v6];
      break;
    case 0x1001u:
      v9 = (&off_6205AB2C)[11 * v6];
      break;
    case 0x1002u:
      v9 = (&off_6205AB34)[11 * v6];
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
/* 6204FF87..6204FFC0  57 B */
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
/* 6204FFC0..6204FFE1  33 B */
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

/* ===== ___ld12mul ===== */
/* 6204FFE1..62050201  544 B */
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
/* 62050201..6205027D  124 B */
void __cdecl __multtenpow12(_WORD *a1, int a2, int a3)
{
  int *v3; // ebx
  char v4; // al
  int v5; // eax
  int *v6; // esi
  _DWORD *v7; // esi
  __int64 v8; // [esp+4h] [ebp-Ch] BYREF
  int v9; // [esp+Ch] [ebp-4h]

  v3 = &dword_6205B390[-24];
  if ( a2 )
  {
    if ( a2 < 0 )
    {
      a2 = -a2;
      v3 = &dword_6205B4F0[-24];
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

/* ===== __Getdays ===== */
/* 6205027D..6205030C  143 B */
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
/* 6205030C..620503A1  149 B */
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
/* 620503A1..620505D3  562 B */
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

/* ===== sub_620505EE ===== */
/* 620505EE..620506E8  250 B */
unsigned int __cdecl sub_620505EE(unsigned __int8 *a1, unsigned int a2, unsigned __int8 *a3, int a4, void *a5)
{
  void *v5; // eax
  unsigned __int8 *v6; // esi
  unsigned __int8 v7; // al
  char *v8; // esi
  int v10; // [esp+Ch] [ebp-8h]
  unsigned int v11; // [esp+10h] [ebp-4h] BYREF

  v11 = a2;
  InterlockedIncrement(&dword_6205BB60);
  if ( dword_6205BB5C )
  {
    InterlockedDecrement(&dword_6205BB60);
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
        dword_6205BB54 = 0;
        v8 = (char *)(v6 + 1);
        if ( *v8 == 35 )
        {
          dword_6205BB54 = 1;
          ++v8;
        }
        _expandtime(*v8, a4, &a1, &v11, a5);
        v6 = (unsigned __int8 *)(v8 + 1);
      }
      else
      {
        if ( *((char *)off_6205A67C + 2 * v7 + 1) < 0 && v11 > 1 )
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
    InterlockedDecrement(&dword_6205BB60);
  if ( !v11 )
    return 0;
  *a1 = 0;
  return a2 - v11;
}

/* ===== __expandtime ===== */
/* 620506E8..62050AD7  1007 B */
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
          dword_6205BB58 = dword_6205BB54;
          return _store_num(*a2, 2, a3, a4);
        }
        if ( a1 == 85 )
        {
          dword_6205BB58 = dword_6205BB54;
          v7 = a2;
          v9 = a2[6];
        }
        else
        {
          if ( a1 != 87 )
          {
            if ( a1 == 88 )
            {
              dword_6205BB54 = 0;
              return _store_winword(*(char **)(a5 + 168), (int)a2, (int)a3, (int)a4, a5);
            }
            else
            {
              result = a1 - 89;
              if ( a1 == 89 )
              {
                dword_6205BB58 = dword_6205BB54;
                return _store_num(a2[5] % 100 + 100 * (a2[5] / 100 + 19), 4, a3, a4);
              }
            }
            return result;
          }
          dword_6205BB58 = dword_6205BB54;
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
            dword_6205BB58 = dword_6205BB54;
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
            dword_6205BB58 = dword_6205BB54;
            return _store_num(a2[2], 2, a3, a4);
          default:
            result = a1 - 73;
            if ( a1 != 73 )
              return result;
            dword_6205BB58 = dword_6205BB54;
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
        dword_6205BB58 = dword_6205BB54;
        v15 = a3;
        v12 = a2[4];
        v13 = 2;
        break;
      case 'a':
        return _store_str(*(_DWORD *)(a5 + 4 * a2[6]), a3, a4);
      case 'b':
        return _store_str(*(_DWORD *)(a5 + 4 * a2[4] + 56), a3, a4);
      case 'c':
        if ( dword_6205BB54 )
        {
          dword_6205BB54 = 0;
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
        dword_6205BB58 = dword_6205BB54;
        return _store_num(a2[3], 2, a3, a4);
      default:
        result = a1 - 106;
        if ( a1 != 106 )
          return result;
        v17 = a4;
        dword_6205BB58 = dword_6205BB54;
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
      dword_6205BB58 = dword_6205BB54;
      return _store_num(a2[6], 1, a3, a4);
    case 'x':
      if ( !dword_6205BB54 )
        return _store_winword(*(char **)(a5 + 160), (int)a2, (int)a3, (int)a4, a5);
      dword_6205BB54 = 0;
      return _store_winword(*(char **)(a5 + 164), (int)a2, (int)a3, (int)a4, a5);
    case 'y':
      v16 = a4;
      dword_6205BB58 = dword_6205BB54;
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
/* 62050AD7..62050AFE  39 B */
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
/* 62050AFE..62050B6D  111 B */
int __cdecl _store_num(int a1, unsigned int a2, _DWORD *a3, unsigned int *a4)
{
  int result; // eax
  unsigned int v5; // ecx
  int v6; // [esp+4h] [ebp-4h]

  result = 0;
  v6 = 0;
  if ( dword_6205BB58 )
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
/* 62050B6D..62050BB6  73 B */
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
/* 62050BB6..62050E85  719 B */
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
    dword_6205BB58 = 0;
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
              if ( *((char *)off_6205A67C + 2 * (unsigned __int8)v10 + 1) < 0 )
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
            dword_6205BB58 = 1;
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
            dword_6205BB58 = 1;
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
            dword_6205BB58 = 1;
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
              if ( *((char *)off_6205A67C + 2 * *v20 + 1) < 0 && *a4 > 1u )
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
            dword_6205BB58 = 1;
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
              if ( *((char *)off_6205A67C + 2 * v16 + 1) < 0 && *a4 > 1u )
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
            dword_6205BB58 = 1;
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
            dword_6205BB58 = 1;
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
/* 62050E85..62050FBD  312 B */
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
      sub_62047567(v4);
      return -1;
    }
    strncpy(v9, v4, LocaleInfoA);
    if ( v15 )
      sub_62047567(v4);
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
      if ( dword_6205A670 <= 1 )
        v13 = *((_BYTE *)off_6205A67C + 2 * v12) & 4;
      else
        v13 = _isctype(v12, 4);
      if ( !v13 )
        break;
      ++v11;
      *(_BYTE *)a4 = v12 + 10 * *(_BYTE *)a4 - 48;
    }
    while ( (int)v11 < (int)&dword_6205BA7C );
  }
  return 0;
}

/* ===== sub_62050FBD ===== */
/* 62050FBD..62050FC3  6 B */
int (**sub_62050FBD())[2]
{
  return off_6205B388;
}

/* ===== ___crtGetStringTypeW ===== */
/* 62050FC3..62051188  453 B */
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

  v6 = dword_6205BA80;
  if ( !dword_6205BA80 )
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
    dword_6205BA80 = v6;
  }
  if ( v6 == 1 )
    return GetStringTypeW(dwInfoType, lpSrcStr, cchSrc, lpCharType);
  if ( v6 == 2 )
  {
    if ( !CodePage )
      CodePage = dword_6205BA04;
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
              v14 = dword_6205B9F4;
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
/* 62051188..620511B5  45 B */
char *__cdecl _itoa(int Value, char *Buffer, int Radix)
{
  if ( Radix == 10 && Value < 0 )
    xtoa(Value, Buffer, 10, 1);
  else
    xtoa(Value, Buffer, Radix, 0);
  return Buffer;
}

/* ===== _xtoa ===== */
/* 620511B5..62051211  92 B */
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
/* 62051211..6205123B  42 B */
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
/* 6205123B..62051256  27 B */
char *__cdecl _ultoa(unsigned int Value, char *Buffer, int Radix)
{
  xtoa(Value, Buffer, Radix, 0);
  return Buffer;
}

/* ===== __i64toa ===== */
/* 62051256..62051287  49 B */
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
/* 62051287..6205130D  134 B */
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
/* 6205130D..62051328  27 B */
char *__cdecl _ui64toa(unsigned __int64 Value, char *Buffer, int Radix)
{
  x64toa(Value, Buffer, Radix, 0);
  return Buffer;
}

/* ===== __strcmpi ===== */
/* 62051330..62051400  208 B */
int __cdecl _strcmpi(const char *String1, const char *String2)
{
  int result; // eax
  char v5; // t0
  int v6; // eax
  int v7; // ebx
  int v8; // ebx
  int v9; // [esp-4h] [ebp-14h]
  int v10; // [esp+0h] [ebp-10h]

  if ( dword_6205B9F4 )
  {
    _InterlockedIncrement(&dword_6205BB60);
    if ( dword_6205BB5C > 0 )
    {
      _InterlockedDecrement(&dword_6205BB60);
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
      _InterlockedDecrement(&dword_6205BB60);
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
/* 62051400..62051501  257 B */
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
    if ( dword_6205B9F4 )
    {
      _InterlockedIncrement(&dword_6205BB60);
      if ( dword_6205BB5C > 0 )
      {
        _InterlockedDecrement(&dword_6205BB60);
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
        _InterlockedDecrement(&dword_6205BB60);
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

/* ===== _atol ===== */
/* 62051501..6205158C  139 B */
int __cdecl atol(const char *String)
{
  int v3; // esi
  const char *v4; // edi
  int v5; // ebp
  int v6; // ebx
  int result; // eax

  while ( dword_6205A670 <= 1
        ? *((_BYTE *)off_6205A67C + 2 * *(unsigned __int8 *)String) & 8
        : _isctype(*(unsigned __int8 *)String, 8) )
    ++String;
  v3 = *(unsigned __int8 *)String;
  v4 = String + 1;
  v5 = v3;
  if ( v3 == 45 || v3 == 43 )
    v3 = *(unsigned __int8 *)v4++;
  v6 = 0;
  while ( dword_6205A670 <= 1 ? *((_BYTE *)off_6205A67C + 2 * v3) & 4 : _isctype(v3, 4) )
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
/* 62051597..62051651  186 B */
__int64 __cdecl _atoi64(const char *String)
{
  int v3; // esi
  const char *v4; // edi
  unsigned int v5; // ebx
  unsigned int v6; // ebp
  unsigned __int64 v8; // kr00_8
  __int64 result; // rax
  int v10; // [esp+10h] [ebp-4h]

  while ( dword_6205A670 <= 1
        ? *((_BYTE *)off_6205A67C + 2 * *(unsigned __int8 *)String) & 8
        : _isctype(*(unsigned __int8 *)String, 8) )
    ++String;
  v3 = *(unsigned __int8 *)String;
  v4 = String + 1;
  v10 = v3;
  if ( v3 == 45 || v3 == 43 )
    v3 = *(unsigned __int8 *)v4++;
  v5 = 0;
  v6 = 0;
  while ( dword_6205A670 <= 1 ? *((_BYTE *)off_6205A67C + 2 * v3) & 4 : _isctype(v3, 4) )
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

/* ===== ___tzset ===== */
/* 62051651..6205167F  46 B */
void __tzset()
{
  if ( !dword_6205BB40 )
  {
    _lock(11);
    if ( !dword_6205BB40 )
    {
      _tzset_lk();
      ++dword_6205BB40;
    }
    _unlock(11);
  }
}

/* ===== __tzset ===== */
/* 6205167F..62051695  22 B */
void __cdecl _tzset()
{
  _lock(11);
  _tzset_lk();
  _unlock(11);
}

/* ===== __tzset_lk ===== */
/* 62051695..6205191C  647 B */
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
  dword_6205B6F0 = -1;
  dword_6205B6E0 = -1;
  dword_6205BA88 = 0;
  v0 = getenv("TZ");
  v1 = v0;
  if ( !v0 )
  {
    _unlock(12);
    if ( GetTimeZoneInformation(&TimeZoneInformation) == -1 )
      return;
    dword_6205B64C = 60 * TimeZoneInformation.Bias;
    dword_6205BA88 = 1;
    if ( TimeZoneInformation.StandardDate.wMonth )
      dword_6205B64C = 60 * TimeZoneInformation.StandardBias + 60 * TimeZoneInformation.Bias;
    if ( TimeZoneInformation.DaylightDate.wMonth && TimeZoneInformation.DaylightBias )
    {
      dword_6205B650 = 1;
      dword_6205B654 = 60 * (TimeZoneInformation.DaylightBias - TimeZoneInformation.StandardBias);
    }
    else
    {
      dword_6205B650 = 0;
      dword_6205B654 = 0;
    }
    if ( !WideCharToMultiByte(
            dword_6205BA04,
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
           dword_6205BA04,
           0x220u,
           TimeZoneInformation.DaylightName,
           -1,
           off_6205B6DC,
           63,
           0,
           &UsedDefaultChar)
      && !UsedDefaultChar )
    {
      off_6205B6DC[63] = 0;
      return;
    }
LABEL_41:
    *off_6205B6DC = 0;
    return;
  }
  if ( *v0 && (!dword_6205BB3C || strcmp(v0, dword_6205BB3C)) )
  {
    sub_62047567(dword_6205BB3C);
    v2 = strlen(v1);
    v3 = (char *)malloc(v2 + 1);
    dword_6205BB3C = v3;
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
      dword_6205B64C = v5;
      while ( 1 )
      {
        v6 = *v4;
        if ( *v4 != 43 && (v6 < 48 || v6 > 57) )
          break;
        ++v4;
      }
      if ( *v4 == 58 )
      {
        v5 = 60 * atol(++v4) + dword_6205B64C;
        dword_6205B64C = v5;
        while ( *v4 >= 48 && *v4 <= 57 )
          ++v4;
        if ( *v4 == 58 )
        {
          v5 = atol(++v4) + dword_6205B64C;
          dword_6205B64C = v5;
          while ( *v4 >= 48 && *v4 <= 57 )
            ++v4;
        }
      }
      if ( v8 )
        dword_6205B64C = -v5;
      v7 = *v4;
      dword_6205B650 = v7;
      if ( v7 )
      {
        strncpy(off_6205B6DC, v4, 3u);
        off_6205B6DC[3] = 0;
        return;
      }
      goto LABEL_41;
    }
  }
  _unlock(12);
}

/* ===== __isindst_0 ===== */
/* 6205193D..62051AE9  428 B */
BOOL __cdecl _isindst_0(_DWORD *a1)
{
  int v2; // eax
  int v3; // ecx
  int v4; // eax

  if ( !dword_6205B650 )
    return 0;
  v2 = a1[5];
  if ( v2 != dword_6205B6E0 || v2 != dword_6205B6F0 )
  {
    if ( dword_6205BA88 )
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
  if ( dword_6205B6E4 < dword_6205B6F4 )
  {
    if ( v3 >= dword_6205B6E4 && v3 <= dword_6205B6F4 )
    {
      if ( v3 > dword_6205B6E4 && v3 < dword_6205B6F4 )
        return 1;
      goto LABEL_24;
    }
    return 0;
  }
  if ( v3 < dword_6205B6F4 || v3 > dword_6205B6E4 )
    return 1;
  if ( v3 > dword_6205B6F4 && v3 < dword_6205B6E4 )
    return 0;
LABEL_24:
  v4 = 1000 * (*a1 + 60 * (a1[1] + 60 * a1[2]));
  if ( v3 == dword_6205B6E4 )
    return v4 >= dword_6205B6E8;
  else
    return v4 < dword_6205B6F8;
}

/* ===== _cvtdate ===== */
/* 62051AE9..62051C29  320 B */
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
      v12 = dword_6205B730[a4];
    else
      v12 = dword_6205B6FC[a4];
    v13 = v12 + 1;
    v14 = (365 * a3 + ((a3 - 1) >> 2) + v12 + 1 - 25563) % 7;
    if ( v14 > a6 )
      v15 = a6 + 7 * a5 - v14 + v13;
    else
      v15 = v13 + a6 + 7 * a5 - v14 - 7;
    if ( a5 == 5 )
    {
      if ( v22 )
        v16 = dword_6205B734[a4];
      else
        v16 = dword_6205B700[a4];
      if ( v15 > v16 )
        v15 -= 7;
    }
  }
  else
  {
    if ( (a3 & 3) != 0 )
      v17 = dword_6205B730[a4];
    else
      v17 = dword_6205B6FC[a4];
    v15 = a7 + v17;
  }
  if ( a1 == 1 )
  {
    dword_6205B6E4 = v15;
    dword_6205B6E0 = a3;
    result = a11 + 1000 * (a10 + 60 * (a9 + 60 * a8));
    dword_6205B6E8 = result;
    return result;
  }
  dword_6205B6F4 = v15;
  v19 = 1000 * (a10 + dword_6205B654 + 60 * (a9 + 60 * a8));
  v20 = a11 + v19 < 0;
  result = a11 + v19;
  dword_6205B6F8 = result;
  if ( v20 )
  {
    result += 86400000;
    v21 = v15 - 1;
    dword_6205B6F8 = result;
LABEL_24:
    dword_6205B6F4 = v21;
    goto LABEL_25;
  }
  if ( result >= 86400000 )
  {
    result -= 86400000;
    v21 = v15 + 1;
    dword_6205B6F8 = result;
    goto LABEL_24;
  }
LABEL_25:
  dword_6205B6F0 = a3;
  return result;
}

/* ===== ___crtGetLocaleInfoW ===== */
/* 62051C29..62051D3C  275 B */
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

  v5 = dword_6205BB44;
  if ( !dword_6205BB44 )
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
    dword_6205BB44 = v10;
  }
  if ( v5 == 1 )
    return GetLocaleInfoW(Locale, LCType, lpLCData, cchData);
  if ( v5 != 2 )
    return 0;
  if ( !CodePage )
    CodePage = dword_6205BA04;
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
/* 62051D3C..62051E5A  286 B */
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

  v5 = dword_6205BB48;
  if ( !dword_6205BB48 )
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
    dword_6205BB48 = v10;
  }
  if ( v5 == 2 )
    return GetLocaleInfoA(Locale, LCType, lpLCData, cchData);
  if ( v5 != 1 )
    return 0;
  if ( !CodePage )
    CodePage = dword_6205BA04;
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

/* ===== __aulldiv ===== */
/* 62051E60..62051EC8  104 B */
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
/* 62051ED0..62051F45  117 B */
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

/* ===== __allmul ===== */
/* 62051F50..62051F84  52 B */
unsigned __int64 __stdcall _allmul(__int64 a1, __int64 a2)
{
  if ( HIDWORD(a1) | HIDWORD(a2) )
    return a1 * a2;
  else
    return (unsigned int)a2 * (unsigned __int64)(unsigned int)a1;
}

/* ===== _getenv ===== */
/* 62051FA5..62052022  125 B */
char *__cdecl getenv(const char *VarName)
{
  const char **v1; // esi
  size_t v2; // edi

  v1 = (const char **)dword_6205B818;
  if ( dword_6205BECC )
  {
    if ( dword_6205B818 || dword_6205B820 && !__wtomb_environ() && (v1 = (const char **)dword_6205B818) != 0 )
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
/* 62052022..62052061  63 B */
int __cdecl _mbsnbicoll(const unsigned __int8 *Str1, const unsigned __int8 *Str2, size_t MaxCount)
{
  int v4; // eax

  if ( !MaxCount )
    return 0;
  v4 = __crtCompareStringA(dword_6205BD84, 1u, (PCNZCH)Str1, MaxCount, (PCNZCH)Str2, MaxCount, CodePage);
  if ( v4 )
    return v4 - 2;
  else
    return 0x7FFFFFFF;
}

/* ===== ___wtomb_environ ===== */
/* 62052061..620520CF  110 B */
int __wtomb_environ()
{
  int v0; // esi
  const WCHAR *v1; // eax
  size_t v2; // eax
  int v3; // ebp
  CHAR *v4; // eax
  char *Str; // [esp+10h] [ebp-4h]

  v0 = dword_6205B820;
  v1 = *(const WCHAR **)dword_6205B820;
  if ( !*(_DWORD *)dword_6205B820 )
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
/* 620520CF..6205234C  637 B */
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

  if ( !dword_6205BB4C )
  {
    if ( CompareStringW(0, 0, &String2, 1, &String2, 1) )
    {
      dword_6205BB4C = 1;
    }
    else
    {
      if ( !CompareStringA(0, 0, String1, 1, String1, 1) )
        return 0;
      dword_6205BB4C = 2;
    }
  }
  v7 = cchCount1;
  if ( cchCount1 > 0 )
    v7 = strncnt_0(lpString1, cchCount1);
  if ( cchCount2 > 0 )
    cchCount2 = strncnt_0(lpString2, cchCount2);
  if ( dword_6205BB4C == 2 )
    return CompareStringA(Locale, dwCmpFlags, lpString1, v7, lpString2, cchCount2);
  if ( dword_6205BB4C == 1 )
  {
    if ( !CodePage )
      CodePage = dword_6205BA04;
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
/* 6205234C..62052377  43 B */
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
/* 62052377..620524FE  391 B */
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
  v4 = dword_6205B818;
  v5 = v3[1] == 0;
  if ( dword_6205B818 == (LPVOID)dword_6205B81C )
  {
    v4 = (void *)copy_environ(dword_6205B818);
    dword_6205B818 = v4;
  }
  if ( !v4 )
  {
    if ( a2 && dword_6205B820 )
    {
      if ( __wtomb_environ() )
        return -1;
    }
    else
    {
      if ( v5 )
        return 0;
      v7 = malloc(4u);
      dword_6205B818 = v7;
      if ( !v7 )
        return -1;
      *v7 = 0;
      if ( !dword_6205B820 )
      {
        v8 = malloc(4u);
        dword_6205B820 = (int)v8;
        if ( !v8 )
          return -1;
        *v8 = 0;
      }
    }
  }
  v9 = dword_6205B818;
  lpMem = dword_6205B818;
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
    sub_62047567(v18);
    while ( *v12 )
    {
      ++v11;
      *v12 = v12[1];
      ++v12;
    }
    v13 = sub_620493DC(lpMem, 4 * v11);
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
          sub_62047567(v16);
        }
      }
      return 0;
    }
LABEL_30:
    dword_6205B818 = v13;
    goto LABEL_31;
  }
  if ( !v5 )
  {
    if ( v10 < 0 )
      v11 = -v10;
    v13 = sub_620493DC(v9, 4 * v11 + 8);
    if ( !v13 )
      return -1;
    *((_DWORD *)v13 + v11) = Str;
    *((_DWORD *)v13 + v11 + 1) = 0;
    goto LABEL_30;
  }
  return 0;
}

/* ===== _findenv ===== */
/* 620524FE..62052556  88 B */
int __cdecl findenv(unsigned __int8 *Str1, size_t MaxCount)
{
  char *v2; // esi
  const unsigned __int8 *v3; // eax
  char v4; // al

  v2 = (char *)dword_6205B818;
  v3 = *(const unsigned __int8 **)dword_6205B818;
  if ( !*(_DWORD *)dword_6205B818 )
    return -((v2 - (_BYTE *)dword_6205B818) >> 2);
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
      return -((v2 - (_BYTE *)dword_6205B818) >> 2);
  }
  return (v2 - (_BYTE *)dword_6205B818) >> 2;
}

/* ===== _copy_environ ===== */
/* 62052556..620525BD  103 B */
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
/* 620525BD..62052654  151 B */
unsigned __int8 *__cdecl _mbschr(const unsigned __int8 *Str, unsigned int C)
{
  const unsigned __int8 *i; // esi
  unsigned __int16 v4; // bx
  unsigned __int8 v5; // al

  if ( !dword_6205BB7C )
    return (unsigned __int8 *)strchr((const char *)Str, C);
  _lock(25);
  for ( i = Str; ; ++i )
  {
    v4 = *i;
    if ( !*i )
      break;
    if ( (byte_6205BC81[(unsigned __int8)v4] & 4) != 0 )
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
/* 62052654..6205267F  43 B */
char *__cdecl _strdup(const char *Source)
{
  size_t v1; // eax
  char *v2; // eax

  if ( Source && (v1 = strlen(Source), (v2 = (char *)malloc(v1 + 1)) != 0) )
    return strcpy(v2, Source);
  else
    return 0;
}

/* ===== RtlUnwind ===== */
/* 62052680..62052686  6 B */
// attributes: thunk
void __stdcall RtlUnwind(PVOID TargetFrame, PVOID TargetIp, PEXCEPTION_RECORD ExceptionRecord, PVOID ReturnValue)
{
  __imp_RtlUnwind(TargetFrame, TargetIp, ExceptionRecord, ReturnValue);
}

/* ===== GetLastError ===== */
/* 62052686..6205268C  6 B */
// attributes: thunk
DWORD __stdcall GetLastError()
{
  return __imp_GetLastError();
}

/* ===== CreateThread ===== */
/* 6205268C..62052692  6 B */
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
/* 62052692..62052698  6 B */
// attributes: thunk
DWORD __stdcall GetCurrentThreadId_0()
{
  return GetCurrentThreadId();
}

/* ===== TlsSetValue ===== */
/* 62052698..6205269E  6 B */
// attributes: thunk
BOOL __stdcall TlsSetValue(DWORD dwTlsIndex, LPVOID lpTlsValue)
{
  return __imp_TlsSetValue(dwTlsIndex, lpTlsValue);
}

/* ===== ExitThread ===== */
/* 6205269E..620526A4  6 B */
// attributes: thunk
void __stdcall __noreturn ExitThread(DWORD dwExitCode)
{
  __imp_ExitThread(dwExitCode);
}

/* ===== HeapFree ===== */
/* 620526A4..620526AA  6 B */
// attributes: thunk
BOOL __stdcall HeapFree(HANDLE hHeap, DWORD dwFlags, LPVOID lpMem)
{
  return __imp_HeapFree(hHeap, dwFlags, lpMem);
}

/* ===== HeapAlloc ===== */
/* 620526AA..620526B0  6 B */
// attributes: thunk
LPVOID __stdcall HeapAlloc(HANDLE hHeap, DWORD dwFlags, SIZE_T dwBytes)
{
  return __imp_HeapAlloc(hHeap, dwFlags, dwBytes);
}

/* ===== GetCommandLineA ===== */
/* 620526B0..620526B6  6 B */
// attributes: thunk
LPSTR __stdcall GetCommandLineA()
{
  return __imp_GetCommandLineA();
}

/* ===== GetVersion ===== */
/* 620526B6..620526BC  6 B */
// attributes: thunk
DWORD __stdcall GetVersion()
{
  return __imp_GetVersion();
}

/* ===== RaiseException ===== */
/* 620526BC..620526C2  6 B */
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
/* 620526C2..620526C8  6 B */
// attributes: thunk
DWORD __stdcall TlsAlloc()
{
  return __imp_TlsAlloc();
}

/* ===== TlsFree ===== */
/* 620526C8..620526CE  6 B */
// attributes: thunk
BOOL __stdcall TlsFree(DWORD dwTlsIndex)
{
  return __imp_TlsFree(dwTlsIndex);
}

/* ===== SetLastError ===== */
/* 620526CE..620526D4  6 B */
// attributes: thunk
void __stdcall SetLastError(DWORD dwErrCode)
{
  __imp_SetLastError(dwErrCode);
}

/* ===== TlsGetValue ===== */
/* 620526D4..620526DA  6 B */
// attributes: thunk
LPVOID __stdcall TlsGetValue(DWORD dwTlsIndex)
{
  return __imp_TlsGetValue(dwTlsIndex);
}

/* ===== GetCurrentThread_0 ===== */
/* 620526DA..620526E0  6 B */
// attributes: thunk
HANDLE __stdcall GetCurrentThread_0()
{
  return GetCurrentThread();
}

/* ===== GetProcAddress ===== */
/* 620526E0..620526E6  6 B */
// attributes: thunk
FARPROC __stdcall GetProcAddress(HMODULE hModule, LPCSTR lpProcName)
{
  return __imp_GetProcAddress(hModule, lpProcName);
}

/* ===== GetModuleHandleA ===== */
/* 620526E6..620526EC  6 B */
// attributes: thunk
HMODULE __stdcall GetModuleHandleA(LPCSTR lpModuleName)
{
  return __imp_GetModuleHandleA(lpModuleName);
}

/* ===== ExitProcess ===== */
/* 620526EC..620526F2  6 B */
// attributes: thunk
void __stdcall __noreturn ExitProcess(UINT uExitCode)
{
  __imp_ExitProcess(uExitCode);
}

/* ===== TerminateProcess ===== */
/* 620526F2..620526F8  6 B */
// attributes: thunk
BOOL __stdcall TerminateProcess(HANDLE hProcess, UINT uExitCode)
{
  return __imp_TerminateProcess(hProcess, uExitCode);
}

/* ===== GetCurrentProcess ===== */
/* 620526F8..620526FE  6 B */
// attributes: thunk
HANDLE __stdcall GetCurrentProcess()
{
  return __imp_GetCurrentProcess();
}

/* ===== UnhandledExceptionFilter ===== */
/* 620526FE..62052704  6 B */
// attributes: thunk
LONG __stdcall UnhandledExceptionFilter(struct _EXCEPTION_POINTERS *ExceptionInfo)
{
  return __imp_UnhandledExceptionFilter(ExceptionInfo);
}

/* ===== HeapReAlloc ===== */
/* 62052704..6205270A  6 B */
// attributes: thunk
LPVOID __stdcall HeapReAlloc(HANDLE hHeap, DWORD dwFlags, LPVOID lpMem, SIZE_T dwBytes)
{
  return __imp_HeapReAlloc(hHeap, dwFlags, lpMem, dwBytes);
}

/* ===== HeapSize ===== */
/* 6205270A..62052710  6 B */
// attributes: thunk
SIZE_T __stdcall HeapSize(HANDLE hHeap, DWORD dwFlags, LPCVOID lpMem)
{
  return __imp_HeapSize(hHeap, dwFlags, lpMem);
}

/* ===== GetModuleFileNameA ===== */
/* 62052710..62052716  6 B */
// attributes: thunk
DWORD __stdcall GetModuleFileNameA(HMODULE hModule, LPSTR lpFilename, DWORD nSize)
{
  return __imp_GetModuleFileNameA(hModule, lpFilename, nSize);
}

/* ===== GetEnvironmentVariableA ===== */
/* 62052716..6205271C  6 B */
// attributes: thunk
DWORD __stdcall GetEnvironmentVariableA(LPCSTR lpName, LPSTR lpBuffer, DWORD nSize)
{
  return __imp_GetEnvironmentVariableA(lpName, lpBuffer, nSize);
}

/* ===== GetVersionExA ===== */
/* 6205271C..62052722  6 B */
// attributes: thunk
BOOL __stdcall GetVersionExA(LPOSVERSIONINFOA lpVersionInformation)
{
  return __imp_GetVersionExA(lpVersionInformation);
}

/* ===== HeapDestroy ===== */
/* 62052722..62052728  6 B */
// attributes: thunk
BOOL __stdcall HeapDestroy(HANDLE hHeap)
{
  return __imp_HeapDestroy(hHeap);
}

/* ===== HeapCreate ===== */
/* 62052728..6205272E  6 B */
// attributes: thunk
HANDLE __stdcall HeapCreate(DWORD flOptions, SIZE_T dwInitialSize, SIZE_T dwMaximumSize)
{
  return __imp_HeapCreate(flOptions, dwInitialSize, dwMaximumSize);
}

/* ===== VirtualFree ===== */
/* 6205272E..62052734  6 B */
// attributes: thunk
BOOL __stdcall VirtualFree(LPVOID lpAddress, SIZE_T dwSize, DWORD dwFreeType)
{
  return __imp_VirtualFree(lpAddress, dwSize, dwFreeType);
}

/* ===== VirtualAlloc ===== */
/* 62052734..6205273A  6 B */
// attributes: thunk
LPVOID __stdcall VirtualAlloc(LPVOID lpAddress, SIZE_T dwSize, DWORD flAllocationType, DWORD flProtect)
{
  return __imp_VirtualAlloc(lpAddress, dwSize, flAllocationType, flProtect);
}

/* ===== IsBadWritePtr ===== */
/* 6205273A..62052740  6 B */
// attributes: thunk
BOOL __stdcall IsBadWritePtr(LPVOID lp, UINT_PTR ucb)
{
  return __imp_IsBadWritePtr(lp, ucb);
}

/* ===== FatalAppExitA ===== */
/* 62052740..62052746  6 B */
// attributes: thunk
void __stdcall __noreturn FatalAppExitA(UINT uAction, LPCSTR lpMessageText)
{
  __imp_FatalAppExitA(uAction, lpMessageText);
}

/* ===== SetHandleCount ===== */
/* 62052746..6205274C  6 B */
// attributes: thunk
UINT __stdcall SetHandleCount(UINT uNumber)
{
  return __imp_SetHandleCount(uNumber);
}

/* ===== GetStdHandle ===== */
/* 6205274C..62052752  6 B */
// attributes: thunk
HANDLE __stdcall GetStdHandle(DWORD nStdHandle)
{
  return __imp_GetStdHandle(nStdHandle);
}

/* ===== GetFileType ===== */
/* 62052752..62052758  6 B */
// attributes: thunk
DWORD __stdcall GetFileType(HANDLE hFile)
{
  return __imp_GetFileType(hFile);
}

/* ===== GetStartupInfoA ===== */
/* 62052758..6205275E  6 B */
// attributes: thunk
void __stdcall GetStartupInfoA(LPSTARTUPINFOA lpStartupInfo)
{
  __imp_GetStartupInfoA(lpStartupInfo);
}

/* ===== FreeEnvironmentStringsA ===== */
/* 6205275E..62052764  6 B */
// attributes: thunk
BOOL __stdcall FreeEnvironmentStringsA(LPCH penv)
{
  return __imp_FreeEnvironmentStringsA(penv);
}

/* ===== FreeEnvironmentStringsW ===== */
/* 62052764..6205276A  6 B */
// attributes: thunk
BOOL __stdcall FreeEnvironmentStringsW(LPWCH penv)
{
  return __imp_FreeEnvironmentStringsW(penv);
}

/* ===== WideCharToMultiByte ===== */
/* 6205276A..62052770  6 B */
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
/* 62052770..62052776  6 B */
// attributes: thunk
LPCH __stdcall GetEnvironmentStrings()
{
  return __imp_GetEnvironmentStrings();
}

/* ===== GetEnvironmentStringsW ===== */
/* 62052776..6205277C  6 B */
// attributes: thunk
LPWCH __stdcall GetEnvironmentStringsW()
{
  return __imp_GetEnvironmentStringsW();
}

/* ===== WriteFile ===== */
/* 6205277C..62052782  6 B */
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

/* ===== SetUnhandledExceptionFilter ===== */
/* 62052782..62052788  6 B */
// attributes: thunk
LPTOP_LEVEL_EXCEPTION_FILTER __stdcall SetUnhandledExceptionFilter(LPTOP_LEVEL_EXCEPTION_FILTER lpTopLevelExceptionFilter)
{
  return __imp_SetUnhandledExceptionFilter(lpTopLevelExceptionFilter);
}

/* ===== IsBadReadPtr ===== */
/* 62052788..6205278E  6 B */
// attributes: thunk
BOOL __stdcall IsBadReadPtr(const void *lp, UINT_PTR ucb)
{
  return __imp_IsBadReadPtr(lp, ucb);
}

/* ===== IsBadCodePtr ===== */
/* 6205278E..62052794  6 B */
// attributes: thunk
BOOL __stdcall IsBadCodePtr(FARPROC lpfn)
{
  return __imp_IsBadCodePtr(lpfn);
}

/* ===== GetCPInfo ===== */
/* 62052794..6205279A  6 B */
// attributes: thunk
BOOL __stdcall GetCPInfo(UINT CodePage, LPCPINFO lpCPInfo)
{
  return __imp_GetCPInfo(CodePage, lpCPInfo);
}

/* ===== GetACP ===== */
/* 6205279A..620527A0  6 B */
// attributes: thunk
UINT __stdcall GetACP()
{
  return __imp_GetACP();
}

/* ===== GetOEMCP ===== */
/* 620527A0..620527A6  6 B */
// attributes: thunk
UINT __stdcall GetOEMCP()
{
  return __imp_GetOEMCP();
}

/* ===== LoadLibraryA ===== */
/* 620527A6..620527AC  6 B */
// attributes: thunk
HMODULE __stdcall LoadLibraryA(LPCSTR lpLibFileName)
{
  return __imp_LoadLibraryA(lpLibFileName);
}

/* ===== SetConsoleCtrlHandler ===== */
/* 620527AC..620527B2  6 B */
// attributes: thunk
BOOL __stdcall SetConsoleCtrlHandler(PHANDLER_ROUTINE HandlerRoutine, BOOL Add)
{
  return __imp_SetConsoleCtrlHandler(HandlerRoutine, Add);
}

/* ===== MultiByteToWideChar ===== */
/* 620527B2..620527B8  6 B */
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
/* 620527B8..620527BE  6 B */
// attributes: thunk
BOOL __stdcall GetStringTypeA(LCID Locale, DWORD dwInfoType, LPCSTR lpSrcStr, int cchSrc, LPWORD lpCharType)
{
  return __imp_GetStringTypeA(Locale, dwInfoType, lpSrcStr, cchSrc, lpCharType);
}

/* ===== GetStringTypeW ===== */
/* 620527BE..620527C4  6 B */
// attributes: thunk
BOOL __stdcall GetStringTypeW(DWORD dwInfoType, LPCWCH lpSrcStr, int cchSrc, LPWORD lpCharType)
{
  return __imp_GetStringTypeW(dwInfoType, lpSrcStr, cchSrc, lpCharType);
}

/* ===== Sleep ===== */
/* 620527C4..620527CA  6 B */
// attributes: thunk
void __stdcall Sleep(DWORD dwMilliseconds)
{
  __imp_Sleep(dwMilliseconds);
}

/* ===== LCMapStringA ===== */
/* 620527CA..620527D0  6 B */
// attributes: thunk
int __stdcall LCMapStringA(LCID Locale, DWORD dwMapFlags, LPCSTR lpSrcStr, int cchSrc, LPSTR lpDestStr, int cchDest)
{
  return __imp_LCMapStringA(Locale, dwMapFlags, lpSrcStr, cchSrc, lpDestStr, cchDest);
}

/* ===== LCMapStringW ===== */
/* 620527D0..620527D6  6 B */
// attributes: thunk
int __stdcall LCMapStringW(LCID Locale, DWORD dwMapFlags, LPCWSTR lpSrcStr, int cchSrc, LPWSTR lpDestStr, int cchDest)
{
  return __imp_LCMapStringW(Locale, dwMapFlags, lpSrcStr, cchSrc, lpDestStr, cchDest);
}

/* ===== IsValidLocale ===== */
/* 620527D6..620527DC  6 B */
// attributes: thunk
BOOL __stdcall IsValidLocale(LCID Locale, DWORD dwFlags)
{
  return __imp_IsValidLocale(Locale, dwFlags);
}

/* ===== IsValidCodePage ===== */
/* 620527DC..620527E2  6 B */
// attributes: thunk
BOOL __stdcall IsValidCodePage(UINT CodePage)
{
  return __imp_IsValidCodePage(CodePage);
}

/* ===== GetLocaleInfoA ===== */
/* 620527E2..620527E8  6 B */
// attributes: thunk
int __stdcall GetLocaleInfoA(LCID Locale, LCTYPE LCType, LPSTR lpLCData, int cchData)
{
  return __imp_GetLocaleInfoA(Locale, LCType, lpLCData, cchData);
}

/* ===== EnumSystemLocalesA ===== */
/* 620527E8..620527EE  6 B */
// attributes: thunk
BOOL __stdcall EnumSystemLocalesA(LOCALE_ENUMPROCA lpLocaleEnumProc, DWORD dwFlags)
{
  return __imp_EnumSystemLocalesA(lpLocaleEnumProc, dwFlags);
}

/* ===== GetUserDefaultLCID ===== */
/* 620527EE..620527F4  6 B */
// attributes: thunk
LCID __stdcall GetUserDefaultLCID()
{
  return __imp_GetUserDefaultLCID();
}

/* ===== GetTimeZoneInformation ===== */
/* 620527F4..620527FA  6 B */
// attributes: thunk
DWORD __stdcall GetTimeZoneInformation(LPTIME_ZONE_INFORMATION lpTimeZoneInformation)
{
  return __imp_GetTimeZoneInformation(lpTimeZoneInformation);
}

/* ===== GetLocaleInfoW ===== */
/* 620527FA..62052800  6 B */
// attributes: thunk
int __stdcall GetLocaleInfoW(LCID Locale, LCTYPE LCType, LPWSTR lpLCData, int cchData)
{
  return __imp_GetLocaleInfoW(Locale, LCType, lpLCData, cchData);
}

/* ===== CompareStringA ===== */
/* 62052800..62052806  6 B */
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
/* 62052806..6205280C  6 B */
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
/* 6205280C..62052812  6 B */
// attributes: thunk
BOOL __stdcall SetEnvironmentVariableA(LPCSTR lpName, LPCSTR lpValue)
{
  return __imp_SetEnvironmentVariableA(lpName, lpValue);
}
