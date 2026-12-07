
/* ===== ??0CAppFrame@@IAE@XZ ===== */
/* 620E1000..620E10A2  162 B */
CAppFrame *__thiscall CAppFrame::CAppFrame(CAppFrame *this)
{
  _OSVERSIONINFOA VersionInformation; // [esp+8h] [ebp-94h] BYREF

  *((_DWORD *)this + 1) = 0;
  *((_DWORD *)this + 2) = 0;
  *((_DWORD *)this + 68) = 0;
  *((_DWORD *)this + 69) = 0;
  *((_DWORD *)this + 70) = -2134245376;
  *((_DWORD *)this + 71) = -2146959360;
  *(_DWORD *)this = &CAppFrame::`vftable';
  CAppFrame::ms_pcAppFrame = this;
  *((_DWORD *)this + 75) = 0;
  *((_DWORD *)this + 76) = 0;
  CAppFrame::InitModulePath(this);
  SetCurrentDirectoryA((LPCSTR)this + 12);
  memset(&VersionInformation, 0, sizeof(VersionInformation));
  VersionInformation.dwOSVersionInfoSize = 148;
  GetVersionExA(&VersionInformation);
  if ( VersionInformation.dwPlatformId == 1 && LOWORD(VersionInformation.dwBuildNumber) <= 0x3E8u )
    *((_DWORD *)this + 2) = RegisterWindowMessageA(String);
  return this;
}

/* ===== sub_620E10D0 ===== */
/* 620E10D0..620E1127  87 B */
CAppFrame *__thiscall sub_620E10D0(CAppFrame *this, char a2)
{
  if ( (a2 & 2) != 0 )
  {
    `eh vector destructor iterator'(
      this,
      0x134u,
      *((_DWORD *)this - 1),
      (void (__thiscall *)(void *))CAppFrame::~CAppFrame);
    if ( (a2 & 1) != 0 )
      sub_620E8C50((char *)this - 4);
    return (CAppFrame *)((char *)this - 4);
  }
  else
  {
    CAppFrame::~CAppFrame(this);
    if ( (a2 & 1) != 0 )
      sub_620E8C50(this);
    return this;
  }
}

/* ===== ??1CAppFrame@@MAE@XZ ===== */
/* 620E1130..620E1199  105 B */
void __thiscall CAppFrame::~CAppFrame(CAppFrame *this)
{
  HWND v2; // eax
  tagMSG Msg; // [esp+4h] [ebp-1Ch] BYREF

  v2 = (HWND)*((_DWORD *)this + 68);
  *(_DWORD *)this = &CAppFrame::`vftable';
  if ( IsWindow(v2) )
  {
    Logging((const char *)dword_620FB1A4);
    DestroyWindow(*((HWND *)this + 68));
    while ( PeekMessageA(&Msg, 0, 0, 0, 1u) )
      ;
  }
}

/* ===== ?InitModulePath@CAppFrame@@AAEXXZ ===== */
/* 620E11A0..620E11DC  60 B */
void __thiscall CAppFrame::InitModulePath(CHAR *this)
{
  const CHAR *v2; // esi
  DWORD ModuleFileNameA; // eax
  CHAR v4; // cl
  LPSTR v5; // eax

  v2 = this + 12;
  ModuleFileNameA = GetModuleFileNameA(0, this + 12, 0x104u);
  v4 = this[ModuleFileNameA + 12];
  v5 = &this[ModuleFileNameA + 12];
  if ( v4 != 92 )
  {
    do
      v5 = CharPrevExA(0, v2, v5, 0);
    while ( *v5 != 92 );
  }
  v5[1] = 0;
}

/* ===== ?Create@CAppFrame@@UAEJPAUtagAppCreateState@@@Z ===== */
/* 620E11E0..620E12DC  252 B */
int __thiscall CAppFrame::Create(CAppFrame *this, WNDCLASSEXA *a2)
{
  DWORD v3; // ebx
  const CHAR *style; // esi
  tagRECT rc; // [esp+8h] [ebp-10h] BYREF

  if ( !*((_DWORD *)this + 68) )
  {
    a2->lpfnWndProc = CAppFrame::WndProc;
    a2->cbClsExtra = 0;
    a2->cbWndExtra = 0;
    RegisterClassExA(a2);
    SetRect(&rc, 0, 0, (int)a2[1].lpfnWndProc, a2[1].cbClsExtra);
    *((_DWORD *)this + 73) = a2[1].lpfnWndProc;
    *((_DWORD *)this + 74) = a2[1].cbClsExtra;
    if ( a2[1].hInstance )
    {
      v3 = *((_DWORD *)this + 71);
    }
    else
    {
      v3 = *((_DWORD *)this + 70);
      AdjustWindowRect(&rc, v3, 1);
    }
    *((_DWORD *)this + 68) = CreateWindowExA(
                               0,
                               a2->lpszClassName,
                               (LPCSTR)a2[1].cbSize,
                               v3,
                               0x80000000,
                               0x80000000,
                               rc.right - rc.left,
                               rc.bottom - rc.top,
                               0,
                               0,
                               a2->hInstance,
                               this);
    style = (const CHAR *)a2[1].style;
    if ( style )
      *((_DWORD *)this + 69) = LoadAcceleratorsA(0, style);
  }
  return IsWindow(*((HWND *)this + 68)) ? 0 : 1627389952;
}

/* ===== ??0tagAppCreateState@@QAE@XZ ===== */
/* 620E12E0..620E1311  49 B */
tagAppCreateState *__thiscall tagAppCreateState::tagAppCreateState(tagAppCreateState *this)
{
  *((_DWORD *)this + 13) = 0;
  *((_DWORD *)this + 14) = 0;
  *((_DWORD *)this + 15) = 0;
  *((_DWORD *)this + 16) = 0;
  *((_DWORD *)this + 17) = 1;
  *((_DWORD *)this + 18) = 0;
  *((_DWORD *)this + 19) = 0;
  memset(this, 0, 0x30u);
  *(_DWORD *)this = 48;
  return this;
}

/* ===== ?Run@CAppFrame@@UAEJXZ ===== */
/* 620E1320..620E13BB  155 B */
int __thiscall CAppFrame::Run(HWND *this)
{
  HACCEL v2; // eax
  int result; // eax
  struct tagMSG Msg; // [esp+8h] [ebp-1Ch] BYREF

  ShowWindow(this[68], 1);
  if ( GetMessageA(&Msg, 0, 0, 0) )
  {
    do
    {
      v2 = (HACCEL)this[69];
      if ( !v2 || !TranslateAcceleratorA(Msg.hwnd, v2, &Msg) )
      {
        TranslateMessage(&Msg);
        DispatchMessageA(&Msg);
      }
    }
    while ( GetMessageA(&Msg, 0, 0, 0) );
    this[68] = 0;
    return Msg.wParam;
  }
  else
  {
    result = Msg.wParam;
    this[68] = 0;
  }
  return result;
}

/* ===== ??4tagAppCreateState@@QAEAAU0@ABU0@@Z ===== */
/* 620E13C0..620E13D6  22 B */
void *__thiscall tagAppCreateState::operator=(void *this, const void *a2)
{
  void *result; // eax

  result = this;
  qmemcpy(this, a2, 0x50u);
  return result;
}

/* ===== ?WndProc@CAppFrame@@CGJPAUHWND__@@IIJ@Z ===== */
/* 620E13E0..620E1401  33 B */
int __stdcall CAppFrame::WndProc(HWND a1, unsigned int a2, unsigned int a3, int a4)
{
  return (**(int (__thiscall ***)(struct CAppFrame *, HWND, unsigned int, unsigned int, int))CAppFrame::ms_pcAppFrame)(
           CAppFrame::ms_pcAppFrame,
           a1,
           a2,
           a3,
           a4);
}

/* ===== ?MsgProc@CAppFrame@@EAEJPAUHWND__@@IIJ@Z ===== */
/* 620E1410..620E172D  797 B */
int __thiscall CAppFrame::MsgProc(HWND *this, HWND hWnd, UINT Msg, WPARAM wParam, unsigned int lParam)
{
  int result; // eax
  LONG top; // ecx
  struct tagRECT Rect; // [esp+10h] [ebp-10h] BYREF

  if ( Msg <= 0x111 )
  {
    if ( Msg == 273 )
    {
      (*((void (__thiscall **)(HWND *, WPARAM, unsigned int))*this + 5))(this, wParam, lParam);
    }
    else if ( Msg > 0x16 )
    {
      switch ( Msg )
      {
        case 0x7Eu:
          (*((void (__thiscall **)(HWND *, WPARAM, _DWORD, unsigned int))*this + 8))(
            this,
            wParam,
            (unsigned __int16)lParam,
            HIWORD(lParam));
          break;
        case 0x100u:
          (*((void (__thiscall **)(HWND *, WPARAM, unsigned int))*this + 11))(this, wParam, lParam);
          break;
        case 0x101u:
          (*((void (__thiscall **)(HWND *, WPARAM, unsigned int))*this + 12))(this, wParam, lParam);
          break;
        case 0x102u:
          (*((void (__thiscall **)(HWND *, WPARAM, unsigned int))*this + 3))(this, wParam, lParam);
          break;
        case 0x104u:
          (*((void (__thiscall **)(HWND *, WPARAM, unsigned int))*this + 27))(this, wParam, lParam);
          break;
        case 0x105u:
          (*((void (__thiscall **)(HWND *, WPARAM, unsigned int))*this + 28))(this, wParam, lParam);
          break;
        default:
          goto LABEL_35;
      }
    }
    else
    {
      if ( Msg != 22 )
      {
        switch ( Msg )
        {
          case 1u:
            result = (*((int (__thiscall **)(HWND *, HWND, unsigned int))*this + 6))(this, hWnd, lParam);
            break;
          case 2u:
            (*((void (__thiscall **)(HWND *))*this + 7))(this);
            PostQuitMessage(0);
            return DefWindowProcA(hWnd, Msg, wParam, lParam);
          case 3u:
            GetWindowRect(this[68], &Rect);
            top = Rect.top;
            this[75] = (HWND)Rect.left;
            this[76] = (HWND)top;
            return DefWindowProcA(hWnd, Msg, wParam, lParam);
          case 0xFu:
            (*((void (__thiscall **)(HWND *))*this + 21))(this);
            return DefWindowProcA(hWnd, Msg, wParam, lParam);
          case 0x10u:
            result = (*((int (__thiscall **)(HWND *))*this + 4))(this);
            if ( result )
              return DefWindowProcA(hWnd, Msg, wParam, lParam);
            break;
          case 0x11u:
            result = (*((int (__thiscall **)(HWND *))*this + 22))(this);
            break;
          default:
            goto LABEL_35;
        }
        return result;
      }
      (*((void (__thiscall **)(HWND *, WPARAM))*this + 10))(this, wParam);
    }
    return DefWindowProcA(hWnd, Msg, wParam, lParam);
  }
  switch ( Msg )
  {
    case 0x200u:
      (*((void (__thiscall **)(HWND *, WPARAM, _DWORD, _DWORD))*this + 20))(
        this,
        wParam,
        (__int16)lParam,
        SHIWORD(lParam));
      return DefWindowProcA(hWnd, Msg, wParam, lParam);
    case 0x201u:
      (*((void (__thiscall **)(HWND *, WPARAM, _DWORD, _DWORD))*this + 14))(
        this,
        wParam,
        (__int16)lParam,
        SHIWORD(lParam));
      return DefWindowProcA(hWnd, Msg, wParam, lParam);
    case 0x202u:
      (*((void (__thiscall **)(HWND *, WPARAM, _DWORD, _DWORD))*this + 15))(
        this,
        wParam,
        (__int16)lParam,
        SHIWORD(lParam));
      return DefWindowProcA(hWnd, Msg, wParam, lParam);
    case 0x203u:
      (*((void (__thiscall **)(HWND *, WPARAM, _DWORD, _DWORD))*this + 13))(
        this,
        wParam,
        (__int16)lParam,
        SHIWORD(lParam));
      return DefWindowProcA(hWnd, Msg, wParam, lParam);
    case 0x204u:
      (*((void (__thiscall **)(HWND *, WPARAM, _DWORD, _DWORD))*this + 25))(
        this,
        wParam,
        (__int16)lParam,
        SHIWORD(lParam));
      return DefWindowProcA(hWnd, Msg, wParam, lParam);
    case 0x205u:
      (*((void (__thiscall **)(HWND *, WPARAM, _DWORD, _DWORD))*this + 26))(
        this,
        wParam,
        (__int16)lParam,
        SHIWORD(lParam));
      return DefWindowProcA(hWnd, Msg, wParam, lParam);
    case 0x206u:
      (*((void (__thiscall **)(HWND *, WPARAM, _DWORD, _DWORD))*this + 24))(
        this,
        wParam,
        (__int16)lParam,
        SHIWORD(lParam));
      return DefWindowProcA(hWnd, Msg, wParam, lParam);
    case 0x207u:
      (*((void (__thiscall **)(HWND *, WPARAM, _DWORD, _DWORD))*this + 18))(
        this,
        wParam,
        (__int16)lParam,
        SHIWORD(lParam));
      return DefWindowProcA(hWnd, Msg, wParam, lParam);
    case 0x208u:
      (*((void (__thiscall **)(HWND *, WPARAM, _DWORD, _DWORD))*this + 16))(
        this,
        wParam,
        (__int16)lParam,
        SHIWORD(lParam));
      return DefWindowProcA(hWnd, Msg, wParam, lParam);
    case 0x209u:
      (*((void (__thiscall **)(HWND *, WPARAM, _DWORD, _DWORD))*this + 17))(
        this,
        wParam,
        (__int16)lParam,
        SHIWORD(lParam));
      return DefWindowProcA(hWnd, Msg, wParam, lParam);
    case 0x20Au:
      (*((void (__thiscall **)(HWND *, WPARAM, WPARAM, _DWORD, _DWORD))*this + 19))(
        this,
        wParam,
        HIWORD(wParam),
        (__int16)lParam,
        SHIWORD(lParam));
      return DefWindowProcA(hWnd, Msg, wParam, lParam);
    case 0x233u:
      (*((void (__thiscall **)(HWND *, WPARAM))*this + 9))(this, wParam);
      result = 0;
      break;
    default:
LABEL_35:
      if ( Msg < 0x400 || Msg > 0x7FFF )
      {
        if ( Msg >= 0x8000 && Msg <= 0xBFFF )
          (*((void (__thiscall **)(HWND *, UINT, WPARAM, unsigned int))*this + 2))(this, Msg, wParam, lParam);
      }
      else
      {
        (*((void (__thiscall **)(HWND *, UINT, WPARAM, unsigned int))*this + 29))(this, Msg, wParam, lParam);
      }
      return DefWindowProcA(hWnd, Msg, wParam, lParam);
  }
  return result;
}

/* ===== ?OnApp@CAppFrame@@MAEXIIJ@Z ===== */
/* 620E1870..620E1873  3 B */
void __thiscall CAppFrame::OnApp(CAppFrame *this, unsigned int a2, unsigned int a3, int a4)
{
  ;
}

/* ===== ?OnChar@CAppFrame@@MAEXDJ@Z ===== */
/* 620E1880..620E1883  3 B */
void __thiscall CAppFrame::OnChar(CAppFrame *this, char a2, int a3)
{
  ;
}

/* ===== ?OnClose@CAppFrame@@MAEHXZ ===== */
/* 620E1890..620E1894  4 B */
int __thiscall CAppFrame::OnClose(CAppFrame *this)
{
  return -1;
}

/* ===== ?OnCommand@CAppFrame@@MAEXIJ@Z ===== */
/* 620E18A0..620E18A3  3 B */
void __thiscall CAppFrame::OnCommand(CAppFrame *this, unsigned int a2, int a3)
{
  ;
}

/* ===== ?OnCreate@CAppFrame@@MAEHPAUHWND__@@PAUtagCREATESTRUCTA@@@Z ===== */
/* 620E18B0..620E18B5  5 B */
int __thiscall CAppFrame::OnCreate(CAppFrame *this, HWND a2, struct tagCREATESTRUCTA *a3)
{
  return 0;
}

/* ===== ?OnDestroy@CAppFrame@@MAEXXZ ===== */
/* 620E18C0..620E18C1  1 B */
void __thiscall CAppFrame::OnDestroy(CAppFrame *this)
{
  ;
}

/* ===== ?OnDisplayChange@CAppFrame@@MAEXKKK@Z ===== */
/* 620E18D0..620E18D3  3 B */
void __thiscall CAppFrame::OnDisplayChange(CAppFrame *this, unsigned int a2, unsigned int a3, unsigned int a4)
{
  ;
}

/* ===== ?OnDropFiles@CAppFrame@@MAEXI@Z ===== */
/* 620E18E0..620E18E3  3 B */
void __thiscall CAppFrame::OnDropFiles(CAppFrame *this, unsigned int a2)
{
  ;
}

/* ===== ?OnEndSession@CAppFrame@@MAEXH@Z ===== */
/* 620E18F0..620E18F3  3 B */
void __thiscall CAppFrame::OnEndSession(CAppFrame *this, int a2)
{
  ;
}

/* ===== ?OnKeyDown@CAppFrame@@MAEXHJ@Z ===== */
/* 620E1900..620E1903  3 B */
void __thiscall CAppFrame::OnKeyDown(CAppFrame *this, int a2, int a3)
{
  ;
}

/* ===== ?OnKeyUp@CAppFrame@@MAEXHJ@Z ===== */
/* 620E1910..620E1913  3 B */
void __thiscall CAppFrame::OnKeyUp(CAppFrame *this, int a2, int a3)
{
  ;
}

/* ===== ?OnLButtonDblClk@CAppFrame@@MAEXIUtagPOINT@@@Z ===== */
/* 620E1920..620E1923  3 B */
void __thiscall CAppFrame::OnLButtonDblClk(CAppFrame *this, unsigned int a2, struct tagPOINT a3)
{
  ;
}

/* ===== ?OnLButtonDown@CAppFrame@@MAEXIUtagPOINT@@@Z ===== */
/* 620E1930..620E1933  3 B */
void __thiscall CAppFrame::OnLButtonDown(CAppFrame *this, unsigned int a2, struct tagPOINT a3)
{
  ;
}

/* ===== ?OnLButtonUp@CAppFrame@@MAEXIUtagPOINT@@@Z ===== */
/* 620E1940..620E1943  3 B */
void __thiscall CAppFrame::OnLButtonUp(CAppFrame *this, unsigned int a2, struct tagPOINT a3)
{
  ;
}

/* ===== ?OnMButtonUp@CAppFrame@@MAEXIUtagPOINT@@@Z ===== */
/* 620E1950..620E1953  3 B */
void __thiscall CAppFrame::OnMButtonUp(CAppFrame *this, unsigned int a2, struct tagPOINT a3)
{
  ;
}

/* ===== ?OnMButtonDblClk@CAppFrame@@MAEXIUtagPOINT@@@Z ===== */
/* 620E1960..620E1963  3 B */
void __thiscall CAppFrame::OnMButtonDblClk(CAppFrame *this, unsigned int a2, struct tagPOINT a3)
{
  ;
}

/* ===== ?OnMButtonDown@CAppFrame@@MAEXIUtagPOINT@@@Z ===== */
/* 620E1970..620E1973  3 B */
void __thiscall CAppFrame::OnMButtonDown(CAppFrame *this, unsigned int a2, struct tagPOINT a3)
{
  ;
}

/* ===== ?OnMouseWheel@CAppFrame@@MAEXIFUtagPOINT@@@Z ===== */
/* 620E1980..620E1983  3 B */
void __thiscall CAppFrame::OnMouseWheel(CAppFrame *this, unsigned int a2, __int16 a3, struct tagPOINT a4)
{
  ;
}

/* ===== ?OnMouseMove@CAppFrame@@MAEXIUtagPOINT@@@Z ===== */
/* 620E1990..620E1993  3 B */
void __thiscall CAppFrame::OnMouseMove(CAppFrame *this, unsigned int a2, struct tagPOINT a3)
{
  ;
}

/* ===== ?OnPaint@CAppFrame@@MAEXXZ ===== */
/* 620E19A0..620E19A1  1 B */
void __thiscall CAppFrame::OnPaint(CAppFrame *this)
{
  ;
}

/* ===== ?OnQueryEndSession@CAppFrame@@MAEHXZ ===== */
/* 620E19B0..620E19B6  6 B */
int __thiscall CAppFrame::OnQueryEndSession(CAppFrame *this)
{
  return 1;
}

/* ===== ?OnQueryOpen@CAppFrame@@MAEHXZ ===== */
/* 620E19C0..620E19C6  6 B */
int __thiscall CAppFrame::OnQueryOpen(CAppFrame *this)
{
  return 1;
}

/* ===== ?OnRButtonDblClk@CAppFrame@@MAEXIUtagPOINT@@@Z ===== */
/* 620E19D0..620E19D3  3 B */
void __thiscall CAppFrame::OnRButtonDblClk(CAppFrame *this, unsigned int a2, struct tagPOINT a3)
{
  ;
}

/* ===== ?OnRButtonDown@CAppFrame@@MAEXIUtagPOINT@@@Z ===== */
/* 620E19E0..620E19E3  3 B */
void __thiscall CAppFrame::OnRButtonDown(CAppFrame *this, unsigned int a2, struct tagPOINT a3)
{
  ;
}

/* ===== ?OnRButtonUp@CAppFrame@@MAEXIUtagPOINT@@@Z ===== */
/* 620E19F0..620E19F3  3 B */
void __thiscall CAppFrame::OnRButtonUp(CAppFrame *this, unsigned int a2, struct tagPOINT a3)
{
  ;
}

/* ===== ?OnSysKeyDown@CAppFrame@@MAEXHJ@Z ===== */
/* 620E1A00..620E1A03  3 B */
void __thiscall CAppFrame::OnSysKeyDown(CAppFrame *this, int a2, int a3)
{
  ;
}

/* ===== ?OnSysKeyUp@CAppFrame@@MAEXHJ@Z ===== */
/* 620E1A10..620E1A13  3 B */
void __thiscall CAppFrame::OnSysKeyUp(CAppFrame *this, int a2, int a3)
{
  ;
}

/* ===== ?OnUser@CAppFrame@@MAEXIIJ@Z ===== */
/* 620E1A20..620E1A23  3 B */
void __thiscall CAppFrame::OnUser(CAppFrame *this, unsigned int a2, unsigned int a3, int a4)
{
  ;
}

/* ===== ??BCAppFrame@@QBEPAUHWND__@@XZ ===== */
/* 620E1A30..620E1A3E  14 B */
int __thiscall CAppFrame::operator HWND__ *(_DWORD *this)
{
  if ( this )
    return this[68];
  else
    return 0;
}

/* ===== ?GetModulePath@CAppFrame@@QBEPBDXZ ===== */
/* 620E1A40..620E1A44  4 B */
const char *__thiscall CAppFrame::GetModulePath(CAppFrame *this)
{
  return (char *)this + 12;
}

/* ===== ?GetLastError@CAppFrame@@QBEKXZ ===== */
/* 620E1A50..620E1A54  4 B */
unsigned int __thiscall CAppFrame::GetLastError(CAppFrame *this)
{
  return *((_DWORD *)this + 1);
}

/* ===== ?SetLastError@CAppFrame@@QBEXK@Z ===== */
/* 620E1A60..620E1A6A  10 B */
void __thiscall CAppFrame::SetLastError(CAppFrame *this, unsigned int a2)
{
  *((_DWORD *)this + 1) = a2;
}

/* ===== ?PostClose@CAppFrame@@UBEXXZ ===== */
/* 620E1A70..620E1A84  20 B */
void __thiscall CAppFrame::PostClose(HWND *this)
{
  PostMessageA(this[68], 0x10u, 0, 0);
}

/* ===== ?CheckWheelMessage@CAppFrame@@IAEXI@Z ===== */
/* 620E1A90..620E1A93  3 B */
void __thiscall CAppFrame::CheckWheelMessage(CAppFrame *this, unsigned int a2)
{
  ;
}

/* ===== ?SetActiveWindow@CAppFrame@@QBEPAUHWND__@@XZ ===== */
/* 620E1AA0..620E1AAE  14 B */
HWND __thiscall CAppFrame::SetActiveWindow(HWND *this)
{
  return SetActiveWindow(this[68]);
}

/* ===== ?GetClientRect@CAppFrame@@QBEHPAUtagRECT@@@Z ===== */
/* 620E1AB0..620E1AC5  21 B */
BOOL __thiscall CAppFrame::GetClientRect(HWND *this, struct tagRECT *lpRect)
{
  return GetClientRect(this[68], lpRect);
}

/* ===== ?GetWindowRect@CAppFrame@@QBEHPAUtagRECT@@@Z ===== */
/* 620E1AD0..620E1AE5  21 B */
BOOL __thiscall CAppFrame::GetWindowRect(HWND *this, struct tagRECT *lpRect)
{
  return GetWindowRect(this[68], lpRect);
}

/* ===== ?GetWindowTextA@CAppFrame@@QBEHPADH@Z ===== */
/* 620E1AF0..620E1B0A  26 B */
int __thiscall CAppFrame::GetWindowTextA(HWND *this, LPSTR lpString, int nMaxCount)
{
  return GetWindowTextA(this[68], lpString, nMaxCount);
}

/* ===== ?IsIconic@CAppFrame@@QBEHXZ ===== */
/* 620E1B10..620E1B1E  14 B */
BOOL __thiscall CAppFrame::IsIconic(HWND *this)
{
  return IsIconic(this[68]);
}

/* ===== ?SetWindowPos@CAppFrame@@QBEHPAUHWND__@@HHI@Z ===== */
/* 620E1B20..620E1B4A  42 B */
BOOL __thiscall CAppFrame::SetWindowPos(HWND *this, HWND hWndInsertAfter, int X, int Y, UINT a5)
{
  UINT v5; // eax

  v5 = a5;
  LOBYTE(v5) = a5 | 1;
  return SetWindowPos(this[68], hWndInsertAfter, X, Y, 0, 0, v5);
}

/* ===== ?SetWindowTextA@CAppFrame@@QBEHPBD@Z ===== */
/* 620E1B50..620E1B65  21 B */
BOOL __thiscall CAppFrame::SetWindowTextA(HWND *this, const char *lpString)
{
  return SetWindowTextA(this[68], lpString);
}

/* ===== ?PostMessageA@CAppFrame@@QBEHIIJ@Z ===== */
/* 620E1B70..620E1B8F  31 B */
BOOL __thiscall CAppFrame::PostMessageA(HWND *this, UINT Msg, WPARAM wParam, LPARAM lParam)
{
  return PostMessageA(this[68], Msg, wParam, lParam);
}

/* ===== ?SendMessageA@CAppFrame@@QBEJIIJ@Z ===== */
/* 620E1B90..620E1BAF  31 B */
LRESULT __thiscall CAppFrame::SendMessageA(HWND *this, UINT Msg, WPARAM wParam, LPARAM lParam)
{
  return SendMessageA(this[68], Msg, wParam, lParam);
}

/* ===== ?SetIcon@CAppFrame@@QBEPAUHICON__@@PAU2@H@Z ===== */
/* 620E1BB0..620E1BD6  38 B */
LRESULT __thiscall CAppFrame::SetIcon(HWND *this, LPARAM lParam, int a3)
{
  return SendMessageA(this[68], 0x80u, a3 != 0, lParam);
}

/* ===== ?DrawMenuBar@CAppFrame@@QBEHXZ ===== */
/* 620E1BE0..620E1BEE  14 B */
BOOL __thiscall CAppFrame::DrawMenuBar(HWND *this)
{
  return DrawMenuBar(this[68]);
}

/* ===== ?GetMenu@CAppFrame@@QBEPAUHMENU__@@XZ ===== */
/* 620E1BF0..620E1BFE  14 B */
HMENU __thiscall CAppFrame::GetMenu(HWND *this)
{
  return GetMenu(this[68]);
}

/* ===== ?GetSystemMenu@CAppFrame@@QBEPAUHMENU__@@H@Z ===== */
/* 620E1C00..620E1C15  21 B */
HMENU __thiscall CAppFrame::GetSystemMenu(HWND *this, BOOL bRevert)
{
  return GetSystemMenu(this[68], bRevert);
}

/* ===== ?SetMenu@CAppFrame@@QBEHPAUHMENU__@@@Z ===== */
/* 620E1C20..620E1C35  21 B */
BOOL __thiscall CAppFrame::SetMenu(HWND *this, HMENU hMenu)
{
  return SetMenu(this[68], hMenu);
}

/* ===== ?SetCapture@CAppFrame@@QBEPAUHWND__@@XZ ===== */
/* 620E1C40..620E1C4E  14 B */
HWND __thiscall CAppFrame::SetCapture(HWND *this)
{
  return SetCapture(this[68]);
}

/* ===== ?ReleaseCapture@CAppFrame@@QBEXXZ ===== */
/* 620E1C50..620E1C56  6 B */
// attributes: thunk
BOOL __stdcall CAppFrame::ReleaseCapture()
{
  return ReleaseCapture();
}

/* ===== ?ClientToScreen@CAppFrame@@QBEHPAUtagPOINT@@@Z ===== */
/* 620E1C60..620E1C75  21 B */
BOOL __thiscall CAppFrame::ClientToScreen(HWND *this, struct tagPOINT *lpPoint)
{
  return ClientToScreen(this[68], lpPoint);
}

/* ===== ?ScreenToClient@CAppFrame@@QBEHPAUtagPOINT@@@Z ===== */
/* 620E1C80..620E1C95  21 B */
BOOL __thiscall CAppFrame::ScreenToClient(HWND *this, struct tagPOINT *lpPoint)
{
  return ScreenToClient(this[68], lpPoint);
}

/* ===== ?GetDC@CAppFrame@@QBEPAUHDC__@@XZ ===== */
/* 620E1CA0..620E1CAE  14 B */
HDC __thiscall CAppFrame::GetDC(HWND *this)
{
  return GetDC(this[68]);
}

/* ===== ?ReleaseDC@CAppFrame@@QBEHPAUHDC__@@@Z ===== */
/* 620E1CB0..620E1CC5  21 B */
int __thiscall CAppFrame::ReleaseDC(HWND *this, HDC hDC)
{
  return ReleaseDC(this[68], hDC);
}

/* ===== ??0tagD3DAppCreateState@@QAE@XZ ===== */
/* 620E1CD0..620E1D08  56 B */
tagD3DAppCreateState *__thiscall tagD3DAppCreateState::tagD3DAppCreateState(tagD3DAppCreateState *this)
{
  *((_DWORD *)this + 13) = 0;
  *((_DWORD *)this + 14) = 0;
  *((_DWORD *)this + 15) = 0;
  *((_DWORD *)this + 16) = 0;
  *((_DWORD *)this + 17) = 1;
  *((_DWORD *)this + 18) = 0;
  *((_DWORD *)this + 19) = 0;
  memset(this, 0, 0x30u);
  *((_DWORD *)this + 20) = 0;
  *(_DWORD *)this = 48;
  return this;
}

/* ===== ??4tagD3DAppCreateState@@QAEAAU0@ABU0@@Z ===== */
/* 620E1D10..620E1D26  22 B */
void *__thiscall tagD3DAppCreateState::operator=(void *this, const void *a2)
{
  void *result; // eax

  result = this;
  qmemcpy(this, a2, 0x54u);
  return result;
}

/* ===== ?Is@CD3DFrame@@ABEKK@Z ===== */
/* 620E1D30..620E1D3F  15 B */
unsigned int __thiscall CD3DFrame::Is(CD3DFrame *this, unsigned int a2)
{
  return a2 & *((_DWORD *)this + 77);
}

/* ===== ?Set@CD3DFrame@@ABEXK@Z ===== */
/* 620E1D40..620E1D55  21 B */
void __thiscall CD3DFrame::Set(CD3DFrame *this, unsigned int a2)
{
  *((_DWORD *)this + 77) |= a2;
}

/* ===== ?Reset@CD3DFrame@@ABEXK@Z ===== */
/* 620E1D60..620E1D77  23 B */
void __thiscall CD3DFrame::Reset(CD3DFrame *this, unsigned int a2)
{
  *((_DWORD *)this + 77) &= ~a2;
}

/* ===== ?ConfirmDevice@CD3DFrame@@MAEHABU_D3DCAPS8@@KW4_D3DFORMAT@@@Z ===== */
/* 620E1D80..620E1D88  8 B */
int __thiscall CD3DFrame::ConfirmDevice(
        CD3DFrame *this,
        const struct _D3DCAPS8 *a2,
        unsigned int a3,
        enum _D3DFORMAT a4)
{
  return 1;
}

/* ===== ?OnInitApp@CD3DFrame@@MAEJXZ ===== */
/* 620E1D90..620E1D93  3 B */
int __thiscall CD3DFrame::OnInitApp(CD3DFrame *this)
{
  return 0;
}

/* ===== ?OnInitDevice@CD3DFrame@@MAEJXZ ===== */
/* 620E1DA0..620E1DA3  3 B */
int __thiscall CD3DFrame::OnInitDevice(CD3DFrame *this)
{
  return 0;
}

/* ===== ?OnValidateDevice@CD3DFrame@@MAEJXZ ===== */
/* 620E1DB0..620E1DB3  3 B */
int __thiscall CD3DFrame::OnValidateDevice(CD3DFrame *this)
{
  return 0;
}

/* ===== ?OnUpdateFrame@CD3DFrame@@MAEJM@Z ===== */
/* 620E1DC0..620E1DC5  5 B */
int __thiscall CD3DFrame::OnUpdateFrame(CD3DFrame *this, float a2)
{
  return 0;
}

/* ===== ?OnScene@CD3DFrame@@MAEJXZ ===== */
/* 620E1DD0..620E1DD3  3 B */
int __thiscall CD3DFrame::OnScene(CD3DFrame *this)
{
  return 0;
}

/* ===== ?OnInvalidateDevice@CD3DFrame@@MAEJXZ ===== */
/* 620E1DE0..620E1DE3  3 B */
int __thiscall CD3DFrame::OnInvalidateDevice(CD3DFrame *this)
{
  return 0;
}

/* ===== ?OnDeleteDevice@CD3DFrame@@MAEJXZ ===== */
/* 620E1DF0..620E1DF3  3 B */
int __thiscall CD3DFrame::OnDeleteDevice(CD3DFrame *this)
{
  return 0;
}

/* ===== ?OnCleanupApp@CD3DFrame@@MAEJXZ ===== */
/* 620E1E00..620E1E03  3 B */
int __thiscall CD3DFrame::OnCleanupApp(CD3DFrame *this)
{
  return 0;
}

/* ===== ?OnIntervalEvent@CD3DFrame@@MAEJK@Z ===== */
/* 620E1E10..620E1E15  5 B */
int __thiscall CD3DFrame::OnIntervalEvent(CD3DFrame *this, unsigned int a2)
{
  return 0;
}

/* ===== ?GetD3D@CD3DFrame@@QBEPAUIDirect3D8@@XZ ===== */
/* 620E1E20..620E1E27  7 B */
struct IDirect3D8 *__thiscall CD3DFrame::GetD3D(CD3DFrame *this)
{
  return (struct IDirect3D8 *)*((_DWORD *)this + 93);
}

/* ===== ?GetD3DDevice@CD3DFrame@@QBEPAUIDirect3DDevice8@@XZ ===== */
/* 620E1E30..620E1E37  7 B */
struct IDirect3DDevice8 *__thiscall CD3DFrame::GetD3DDevice(CD3DFrame *this)
{
  return (struct IDirect3DDevice8 *)*((_DWORD *)this + 94);
}

/* ===== ?GetCurrentFPS@CD3DFrame@@QBEMXZ ===== */
/* 620E1E40..620E1E47  7 B */
double __thiscall CD3DFrame::GetCurrentFPS(CD3DFrame *this)
{
  return *((float *)this + 193);
}

/* ===== ?IsGDISurfaceFront@CD3DFrame@@QBEHXZ ===== */
/* 620E1E50..620E1E69  25 B */
BOOL __thiscall CD3DFrame::IsGDISurfaceFront(CD3DFrame *this)
{
  return CD3DFrame::GetCurrentSurfaceNo(this) == *((_DWORD *)this + 98);
}

/* ===== ?Present@CD3DFrame@@ABEJXZ ===== */
/* 620E1E70..620E1E93  35 B */
int __thiscall CD3DFrame::Present(CD3DFrame *this)
{
  int result; // eax

  result = (*(int (__stdcall **)(_DWORD, _DWORD, _DWORD, _DWORD, _DWORD))(**((_DWORD **)this + 94) + 60))(
             *((_DWORD *)this + 94),
             0,
             0,
             0,
             0);
  if ( result >= 0 )
    ++*((_DWORD *)this + 86);
  return result;
}

/* ===== ?PresentGDISurface@CD3DFrame@@QBEXXZ ===== */
/* 620E1EA0..620E1EF5  85 B */
void __thiscall CD3DFrame::PresentGDISurface(CD3DFrame *this)
{
  while ( CD3DFrame::GetCurrentSurfaceNo(this) )
  {
    (*(void (__stdcall **)(_DWORD, _DWORD, _DWORD, int, _DWORD, int, _DWORD))(**((_DWORD **)this + 94) + 144))(
      *((_DWORD *)this + 94),
      0,
      0,
      1,
      0,
      1065353216,
      0);
    if ( (*(int (__stdcall **)(_DWORD, _DWORD, _DWORD, _DWORD, _DWORD))(**((_DWORD **)this + 94) + 60))(
           *((_DWORD *)this + 94),
           0,
           0,
           0,
           0) >= 0 )
      ++*((_DWORD *)this + 86);
  }
}

/* ===== ?GetDeviceClearParam@CD3DFrame@@QBEXPAK0PAM0@Z ===== */
/* 620E1F00..620E1F33  51 B */
void __thiscall CD3DFrame::GetDeviceClearParam(
        CD3DFrame *this,
        unsigned int *a2,
        unsigned int *a3,
        float *a4,
        unsigned int *a5)
{
  *a2 = *((_DWORD *)this + 87);
  *a3 = *((_DWORD *)this + 88);
  *a4 = *((float *)this + 89);
  *a5 = *((_DWORD *)this + 90);
}

/* ===== ??0CD3DFrame@@IAE@XZ ===== */
/* 620E1F40..620E2082  322 B */
CD3DFrame *__thiscall CD3DFrame::CD3DFrame(CD3DFrame *this)
{
  HRESULT v2; // eax
  int v3; // eax

  CAppFrame::CAppFrame(this);
  *((_DWORD *)this + 77) = 0;
  *((_DWORD *)this + 78) = 0;
  *((_DWORD *)this + 79) = 0;
  *((_DWORD *)this + 80) = 0;
  *((_DWORD *)this + 81) = 0;
  *((_DWORD *)this + 82) = 0;
  *((_DWORD *)this + 83) = 16;
  *((_DWORD *)this + 84) = 0;
  *((_DWORD *)this + 85) = 0;
  *((_DWORD *)this + 86) = 0;
  *((_DWORD *)this + 93) = 0;
  *((_DWORD *)this + 94) = 0;
  *((_DWORD *)this + 169) = 0;
  *((_DWORD *)this + 183) = 0;
  *((_DWORD *)this + 184) = 0;
  *((_DWORD *)this + 185) = 0;
  *((_DWORD *)this + 186) = 0;
  *((_DWORD *)this + 187) = 1;
  *((_DWORD *)this + 188) = 0;
  *((_DWORD *)this + 189) = 0;
  memset((char *)this + 680, 0, 0x30u);
  *((_DWORD *)this + 170) = 48;
  *((_DWORD *)this + 190) = 0;
  *((_DWORD *)this + 191) = 0;
  *((_DWORD *)this + 193) = 0;
  *(_DWORD *)this = &CD3DFrame::`vftable';
  v2 = CoInitializeEx(0, 0);
  if ( v2 == -2147417850 )
  {
    Logging((const char *)dword_620FB208);
  }
  else if ( v2 )
  {
    if ( v2 == 1 )
      Logging((const char *)dword_620FB240);
  }
  else
  {
    v3 = *((_DWORD *)this + 77);
    LOBYTE(v3) = v3 | 0x40;
    *((_DWORD *)this + 77) = v3;
  }
  SystemParametersInfoA(0x16u, 0, (char *)this + 364, 0);
  SystemParametersInfoA(0xAu, 0, (char *)this + 368, 0);
  SystemParametersInfoA(0x17u, 2u, 0, 0);
  SystemParametersInfoA(0xBu, 5u, 0, 0);
  return this;
}

/* ===== sub_620E20B0 ===== */
/* 620E20B0..620E2107  87 B */
CD3DFrame *__thiscall sub_620E20B0(CD3DFrame *this, char a2)
{
  if ( (a2 & 2) != 0 )
  {
    `eh vector destructor iterator'(
      this,
      0x308u,
      *((_DWORD *)this - 1),
      (void (__thiscall *)(void *))CD3DFrame::~CD3DFrame);
    if ( (a2 & 1) != 0 )
      sub_620E8C50((char *)this - 4);
    return (CD3DFrame *)((char *)this - 4);
  }
  else
  {
    CD3DFrame::~CD3DFrame(this);
    if ( (a2 & 1) != 0 )
      sub_620E8C50(this);
    return this;
  }
}

/* ===== ??1CD3DFrame@@UAE@XZ ===== */
/* 620E2110..620E222C  284 B */
void __thiscall CD3DFrame::~CD3DFrame(CD3DFrame *this)
{
  int v2; // edi
  int v3; // esi
  int v4; // ebx
  void *v5; // esi
  int v6; // [esp+Ch] [ebp-14h]

  *(_DWORD *)this = &CD3DFrame::`vftable';
  Logging(aCd3dframeDtor);
  if ( *((_DWORD *)this + 93) )
    CD3DFrame::CleanupDevice(this);
  v2 = *((_DWORD *)this + 79);
  if ( v2 )
  {
    v3 = *(_DWORD *)(v2 + 4);
    v6 = *(_DWORD *)(v2 + 8);
    if ( v3 != v6 )
    {
      v4 = v3 + 1084;
      do
      {
        sub_620E2230(v4);
        v3 += 1328;
        v4 += 1328;
      }
      while ( v3 != v6 );
    }
    sub_620E8C50(*(LPVOID *)(v2 + 4));
    *(_DWORD *)(v2 + 4) = 0;
    *(_DWORD *)(v2 + 8) = 0;
    *(_DWORD *)(v2 + 12) = 0;
    sub_620E8C50((LPVOID)v2);
    *((_DWORD *)this + 79) = 0;
  }
  v5 = (void *)*((_DWORD *)this + 191);
  if ( v5 )
  {
    CTimeCounter::~CTimeCounter(*((CTimeCounter **)this + 191));
    sub_620E8C50(v5);
    *((_DWORD *)this + 191) = 0;
  }
  if ( (*((_BYTE *)this + 308) & 0x40) != 0 )
    CoUninitialize();
  SystemParametersInfoA(0x17u, *((_DWORD *)this + 91), 0, 0);
  SystemParametersInfoA(0xBu, *((_DWORD *)this + 92), 0, 0);
  CAppFrame::~CAppFrame(this);
}

/* ===== sub_620E2230 ===== */
/* 620E2230..620E230D  221 B */
int __thiscall sub_620E2230(_DWORD *this)
{
  _DWORD *v1; // esi
  int v2; // ebx
  int v3; // esi
  _DWORD *v4; // eax
  int v5; // edi
  int result; // eax
  int v7; // [esp-8h] [ebp-2Ch]
  _BYTE v8[4]; // [esp+Ch] [ebp-18h] BYREF
  int v9; // [esp+10h] [ebp-14h]
  _DWORD *v10; // [esp+14h] [ebp-10h]
  _BYTE v11[4]; // [esp+18h] [ebp-Ch] BYREF
  _BYTE v12[4]; // [esp+1Ch] [ebp-8h] BYREF
  _BYTE v13[4]; // [esp+20h] [ebp-4h] BYREF

  v1 = this;
  v10 = this;
  v2 = this[55];
  v9 = this[56];
  if ( v2 != v9 )
  {
    v3 = v2 + 20;
    do
    {
      v7 = *(_DWORD *)sub_620E56E0(v11);
      v4 = (_DWORD *)sub_620E56D0(v12);
      sub_620E5930(v13, *v4, v7);
      sub_620E5A00(*(_DWORD *)(v3 + 4));
      *(_DWORD *)(v3 + 4) = 0;
      *(_DWORD *)(v3 + 12) = 0;
      v5 = 0;
      std::_Lockit::_Lockit((std::_Lockit *)v8);
      if ( !--dword_620FEEB4 )
      {
        v5 = dword_620FEEB0;
        dword_620FEEB0 = 0;
      }
      std::_Lockit::~_Lockit((std::_Lockit *)v8);
      if ( v5 )
        sub_620E5A00(v5);
      v2 += 36;
      v3 += 36;
    }
    while ( v2 != v9 );
    v1 = v10;
  }
  result = sub_620E8C50((LPVOID)v1[55]);
  v1[55] = 0;
  v1[56] = 0;
  v1[57] = 0;
  return result;
}

/* ===== ?Create@CD3DFrame@@QAEJPAUtagD3DAppCreateState@@@Z ===== */
/* 620E2310..620E254B  571 B */
int __thiscall CD3DFrame::Create(CD3DFrame *this, struct tagD3DAppCreateState *a2)
{
  int v3; // eax
  int v5; // edx
  bool v6; // zf
  int v7; // eax
  int v8; // eax
  int v9; // eax
  int inited; // esi
  int v11; // eax
  CD3DCursor *v12; // eax
  CD3DCursor *v13; // eax
  int v14; // eax
  int v15; // eax

  Logging((const char *)dword_620FB300);
  if ( a2 )
    qmemcpy((char *)this + 680, a2, 0x54u);
  *((_DWORD *)this + 72) = *((_DWORD *)this + 189);
  v3 = Direct3DCreate8(220);
  *((_DWORD *)this + 93) = v3;
  if ( !v3 )
  {
    Logging((const char *)dword_620FB2C0);
    return 1375731709;
  }
  v5 = *((_DWORD *)this + 185);
  v6 = *((_DWORD *)this + 187) == 0;
  v7 = *((_DWORD *)this + 77);
  *((_DWORD *)this + 73) = *((_DWORD *)this + 184);
  *((_DWORD *)this + 74) = v5;
  if ( v6 )
    LOBYTE(v7) = v7 & 0xF7;
  else
    LOBYTE(v7) = v7 | 8;
  *((_DWORD *)this + 77) = v7;
  v8 = sub_620E8C20(8u);
  if ( v8 )
    v9 = CTimeCounter::CTimeCounter(v8, 0x7FFFFFFF);
  else
    v9 = 0;
  *((_DWORD *)this + 191) = v9;
  if ( !v9 )
    return 838860798;
  inited = CD3DFrame::EnumDevice(this);
  if ( inited )
  {
    v11 = *((_DWORD *)this + 93);
    if ( v11 )
      goto LABEL_29;
    return inited;
  }
  inited = CAppFrame::Create(this, (WNDCLASSEXA *)((char *)this + 680));
  if ( inited )
  {
    v11 = *((_DWORD *)this + 93);
    if ( v11 )
      goto LABEL_29;
    return inited;
  }
  if ( *((_DWORD *)this + 78)
    || ((v12 = (CD3DCursor *)sub_620E8C20(1u)) == 0 ? (v13 = 0) : (v13 = CD3DCursor::CD3DCursor(v12)),
        (*((_DWORD *)this + 78) = v13) != 0) )
  {
    inited = (*(int (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 136))(this);
    if ( inited )
    {
      v11 = *((_DWORD *)this + 93);
      if ( v11 )
      {
LABEL_29:
        (*(void (__stdcall **)(_DWORD))(*(_DWORD *)v11 + 8))(*((_DWORD *)this + 93));
        *((_DWORD *)this + 93) = 0;
        return inited;
      }
      return inited;
    }
    inited = CD3DFrame::InitDevice(this);
    if ( inited )
    {
      v15 = *((_DWORD *)this + 93);
      if ( v15 )
      {
        (*(void (__stdcall **)(_DWORD))(*(_DWORD *)v15 + 8))(*((_DWORD *)this + 93));
        *((_DWORD *)this + 93) = 0;
      }
      return inited;
    }
    (****((void (__thiscall *****)(_DWORD))this + 191))(**((_DWORD **)this + 191));
    *((_DWORD *)this + 77) |= 3u;
    Logging((const char *)dword_620FB280);
    return 0;
  }
  else
  {
    v14 = *((_DWORD *)this + 93);
    if ( v14 )
    {
      (*(void (__stdcall **)(_DWORD))(*(_DWORD *)v14 + 8))(*((_DWORD *)this + 93));
      *((_DWORD *)this + 93) = 0;
    }
    return 838860798;
  }
}

/* ===== ?LoadCursorA@CD3DFrame@@QAEJPBD@Z ===== */
/* 620E2550..620E2572  34 B */
int __thiscall CD3DFrame::LoadCursorA(CD3DFrame *this, const char *a2)
{
  return CD3DCursor::SetCursor(
           *((CD3DCursor **)this + 78),
           *((HWND *)this + 68),
           *((struct IDirect3DDevice8 **)this + 94),
           a2);
}

/* ===== ?EnumDevice@CD3DFrame@@AAEJXZ ===== */
/* 620E2580..620E319B  3099 B */
int __thiscall CD3DFrame::EnumDevice(CD3DFrame *this)
{
  CD3DFrame *v1; // ebp
  int v2; // eax
  int v4; // ebx
  int v5; // eax
  int v6; // eax
  unsigned int v7; // esi
  int v8; // eax
  int v9; // edi
  int v10; // eax
  char v11; // al
  int v12; // eax
  int v13; // edx
  unsigned int v14; // edi
  int v15; // esi
  unsigned int v16; // ebx
  int v17; // eax
  char *v18; // ebx
  int v19; // eax
  unsigned int v20; // ebx
  int v21; // edi
  char *v22; // esi
  int v23; // eax
  int v24; // eax
  int v25; // edx
  unsigned int v26; // esi
  char *v27; // eax
  char *v28; // edi
  char *v29; // ebx
  int v30; // esi
  unsigned int *v31; // esi
  char *v32; // eax
  int v33; // esi
  _DWORD *v34; // edi
  int v35; // ecx
  int v36; // eax
  _DWORD *v37; // edi
  unsigned int v38; // edi
  enum _D3DFORMAT *v39; // esi
  int v40; // eax
  int v41; // eax
  int v42; // eax
  char *v43; // ecx
  char *k; // edi
  _DWORD *v45; // ecx
  char *v46; // eax
  int v47; // edx
  int v48; // edi
  _DWORD *v49; // esi
  unsigned int v50; // edx
  int v51; // edx
  unsigned int v52; // eax
  char *v53; // esi
  unsigned int v54; // eax
  int *v55; // ebx
  int v56; // edi
  int v57; // eax
  int v58; // ebp
  _DWORD *v59; // eax
  _DWORD *v60; // esi
  void *v61; // eax
  bool v62; // cf
  char *v63; // esi
  char *v64; // edi
  unsigned int v65; // ebx
  int v66; // ecx
  int v67; // esi
  int v68; // eax
  char *v69; // ebx
  char *v70; // esi
  int v71; // edi
  _DWORD *v72; // eax
  _DWORD *v73; // eax
  char *v74; // esi
  char *v75; // edi
  int v76; // [esp+78h] [ebp-760h]
  int v77; // [esp+78h] [ebp-760h]
  int v78; // [esp+7Ch] [ebp-75Ch]
  int v79; // [esp+80h] [ebp-758h]
  int v80; // [esp+84h] [ebp-754h]
  int v81; // [esp+84h] [ebp-754h]
  int v82; // [esp+84h] [ebp-754h]
  int v83; // [esp+98h] [ebp-740h] BYREF
  unsigned int v84; // [esp+9Ch] [ebp-73Ch]
  _DWORD *v85; // [esp+A0h] [ebp-738h]
  char v86[4]; // [esp+A4h] [ebp-734h] BYREF
  char *v87; // [esp+A8h] [ebp-730h]
  char *v88; // [esp+ACh] [ebp-72Ch]
  char *v89; // [esp+B0h] [ebp-728h]
  unsigned int v90; // [esp+B4h] [ebp-724h]
  int v91; // [esp+B8h] [ebp-720h] BYREF
  char *v92; // [esp+BCh] [ebp-71Ch]
  char *v93; // [esp+C0h] [ebp-718h]
  char *v94; // [esp+C4h] [ebp-714h]
  int j; // [esp+C8h] [ebp-710h]
  int v96; // [esp+CCh] [ebp-70Ch] BYREF
  unsigned int i; // [esp+D0h] [ebp-708h]
  char *v98; // [esp+D4h] [ebp-704h] BYREF
  CD3DFrame *v99; // [esp+D8h] [ebp-700h] BYREF
  unsigned int v100; // [esp+DCh] [ebp-6FCh] BYREF
  unsigned int v101; // [esp+E0h] [ebp-6F8h]
  char v102; // [esp+E6h] [ebp-6F2h] BYREF
  _BYTE v103[5]; // [esp+E7h] [ebp-6F1h] BYREF
  _DWORD *v104; // [esp+ECh] [ebp-6ECh]
  _DWORD *v105; // [esp+F0h] [ebp-6E8h]
  _DWORD *v106; // [esp+F4h] [ebp-6E4h]
  unsigned int v107; // [esp+F8h] [ebp-6E0h] BYREF
  unsigned int v108; // [esp+FCh] [ebp-6DCh]
  int v109; // [esp+100h] [ebp-6D8h] BYREF
  unsigned int v110; // [esp+104h] [ebp-6D4h] BYREF
  char v111[4]; // [esp+108h] [ebp-6D0h] BYREF
  char v112[4]; // [esp+10Ch] [ebp-6CCh] BYREF
  _DWORD v113[5]; // [esp+110h] [ebp-6C8h] BYREF
  _DWORD v114[5]; // [esp+124h] [ebp-6B4h] BYREF
  char v115[16]; // [esp+138h] [ebp-6A0h] BYREF
  _BYTE v116[20]; // [esp+148h] [ebp-690h] BYREF
  char v117[8]; // [esp+15Ch] [ebp-67Ch] BYREF
  char v118[8]; // [esp+164h] [ebp-674h] BYREF
  char v119[16]; // [esp+16Ch] [ebp-66Ch] BYREF
  char v120[16]; // [esp+17Ch] [ebp-65Ch] BYREF
  char v121[12]; // [esp+18Ch] [ebp-64Ch] BYREF
  CHAR v122[260]; // [esp+198h] [ebp-640h] BYREF
  char v123[1084]; // [esp+29Ch] [ebp-53Ch] BYREF
  char v124[216]; // [esp+6D8h] [ebp-100h] BYREF
  char v125[28]; // [esp+7B0h] [ebp-28h] BYREF
  int v126; // [esp+7D4h] [ebp-4h]

  v1 = this;
  v2 = *((_DWORD *)this + 79);
  v99 = this;
  j = 0;
  if ( v2 )
    return 0;
  Logging((const char *)dword_620FB430);
  v4 = sub_620E8C20(0x10u);
  v98 = (char *)v4;
  v126 = 0;
  if ( v4 )
  {
    sub_620E3290(v124);
    j = 1;
    v5 = *((_DWORD *)v1 + 93);
    LOBYTE(v126) = 1;
    v6 = (*(int (__stdcall **)(int))(*(_DWORD *)v5 + 16))(v5);
    v7 = v6;
    *(_BYTE *)v4 = HIBYTE(v83);
    if ( v6 < 0 )
      v6 = 0;
    v8 = sub_620E8C20(1328 * v6);
    *(_DWORD *)(v4 + 4) = v8;
    v9 = v8;
    if ( v7 )
    {
      i = v7;
      do
      {
        sub_620E74D0(v9, v123);
        v9 += 1328;
        --i;
      }
      while ( i );
    }
    v10 = 1328 * v7 + *(_DWORD *)(v4 + 4);
    *(_DWORD *)(v4 + 8) = v10;
    *(_DWORD *)(v4 + 12) = v10;
  }
  else
  {
    v4 = 0;
  }
  v11 = j;
  *((_DWORD *)v1 + 79) = v4;
  v126 = -1;
  if ( (v11 & 1) != 0 )
    sub_620E5570(v125);
  v12 = *((_DWORD *)v1 + 79);
  if ( !v12 )
    return 838860798;
  v13 = *(_DWORD *)(v12 + 4);
  if ( v13 )
    v14 = (*(_DWORD *)(v12 + 8) - v13) / 1328;
  else
    v14 = 0;
  v15 = 0;
  v16 = 0;
  for ( i = v14; v16 < v14; ++v16 )
  {
    if ( v15 <= (unsigned int)(*(int (__stdcall **)(_DWORD, unsigned int))(**((_DWORD **)v1 + 93) + 24))(
                                *((_DWORD *)v1 + 93),
                                v16) )
      v15 = (*(int (__stdcall **)(_DWORD, unsigned int))(**((_DWORD **)v1 + 93) + 24))(*((_DWORD *)v1 + 93), v16);
  }
  v86[0] = HIBYTE(v83);
  v87 = 0;
  v88 = 0;
  v89 = 0;
  v126 = 3;
  if ( v15 )
  {
    v17 = v15;
    if ( v15 < 0 )
      v17 = 0;
    v18 = (char *)sub_620E8C20(32 * v17);
    sub_620E63E0(v87, v88, v18);
    sub_620E63B0(v87, v88);
    sub_620E8C50(v87);
    v89 = &v18[32 * v15];
    v19 = sub_620E5FB0(v86);
    v87 = v18;
    v88 = &v18[32 * v19];
  }
  v20 = 0;
  v101 = 0;
  if ( v14 )
  {
    v21 = 0;
    for ( j = 0; ; v21 = j )
    {
      (*(void (__stdcall **)(_DWORD, unsigned int, _DWORD, int))(**((_DWORD **)v1 + 93) + 20))(
        *((_DWORD *)v1 + 93),
        v20,
        0,
        v21 + *(_DWORD *)(*((_DWORD *)v1 + 79) + 4));
      (*(void (__stdcall **)(_DWORD, unsigned int, int))(**((_DWORD **)v1 + 93) + 32))(
        *((_DWORD *)v1 + 93),
        v20,
        v21 + *(_DWORD *)(*((_DWORD *)v1 + 79) + 4) + 1068);
      v92 = 0;
      LOBYTE(v91) = HIBYTE(v83);
      v93 = 0;
      v94 = 0;
      LOBYTE(v126) = 4;
      v22 = (char *)sub_620E8C20(0xA4u);
      sub_620E65D0(v92, v93, v22);
      nullsub_1(v92, v93);
      sub_620E8C50(v92);
      v94 = v22 + 164;
      v23 = sub_620E5650(&v91);
      v92 = v22;
      v93 = &v22[4 * v23];
      v24 = (*(int (__stdcall **)(_DWORD, unsigned int))(**((_DWORD **)v1 + 93) + 24))(*((_DWORD *)v1 + 93), v20);
      v25 = *((_DWORD *)v1 + 79);
      v85 = (_DWORD *)v24;
      sub_620E6420(v93, v21 + *(_DWORD *)(v25 + 4) + 1080);
      sub_620E62E0(v87, v88);
      v26 = 0;
      v90 = 0;
      if ( v85 )
      {
        do
        {
          (*(void (__stdcall **)(_DWORD, unsigned int, unsigned int, unsigned int *))(**((_DWORD **)v1 + 93) + 28))(
            *((_DWORD *)v1 + 93),
            v20,
            v26,
            &v107);
          if ( v107 >= 0x280 && v108 >= 0x1E0 )
          {
            v113[2] = v108;
            v113[1] = v107;
            v113[4] = v110;
            LOBYTE(v113[0]) = HIBYTE(v83);
            v113[3] = v109;
            v27 = v88;
            qmemcpy(v116, v113, sizeof(v116));
            v28 = v87;
            v29 = v88;
            if ( v87 != v88 )
            {
              do
              {
                if ( (unsigned __int8)sub_620E32D0(v28, &v116[4]) )
                  break;
                v28 += 32;
              }
              while ( v28 != v29 );
              v27 = v88;
            }
            if ( v28 == v27 )
            {
              sub_620E56A0((char *)&v96 + 3, 0, (char *)&v83 + 3);
              LOBYTE(v126) = 5;
              v30 = (v28 - v87) >> 5;
              sub_620E5FD0(v28, 1, v119);
              v31 = (unsigned int *)&v87[32 * v30];
              LOBYTE(v126) = 4;
              sub_620E5490(v120);
              *v31 = v107;
              v31[1] = v108;
              v31[3] = v110;
              v31[2] = 0;
              v32 = v92;
              if ( v92 == v93 )
                goto LABEL_42;
              while ( *(_DWORD *)v32 != v110 )
              {
                v32 += 4;
                if ( v32 == v93 )
                  goto LABEL_42;
              }
              if ( v32 == v93 )
LABEL_42:
                sub_620E6EA0(v93, 1, &v110);
            }
            sub_620E56F0(v117, &v109);
            v20 = v101;
            v26 = v90;
            v21 = j;
          }
          v90 = ++v26;
        }
        while ( v26 < (unsigned int)v85 );
      }
      v33 = 0;
      sub_620E7B30(v87, v88, v99);
      v34 = (_DWORD *)(v21 + *(_DWORD *)(*((_DWORD *)v1 + 79) + 4) + 1084);
      v35 = **((_DWORD **)v1 + 93);
      v76 = *((_DWORD *)v1 + 93);
      v85 = v34;
      (*(void (__stdcall **)(int, unsigned int, int, _DWORD *))(v35 + 52))(v76, v20, 1, v34);
      v34[58] = 0;
      v34[53] = 0;
      v34[59] = 0;
      v34[60] = 0;
      if ( v92 )
        v33 = (v93 - v92) >> 2;
      v90 = v33;
      v103[1] = HIBYTE(v96);
      v36 = v33;
      if ( v33 < 0 )
        v36 = 0;
      v104 = (_DWORD *)sub_620E8C20(12 * v36);
      v37 = v104;
      if ( v33 )
      {
        v84 = v33;
        do
        {
          sub_620E7860(v37, v121);
          v37 += 3;
          --v84;
        }
        while ( v84 );
      }
      v105 = &v104[3 * v33];
      v106 = v105;
      v38 = 0;
      LOBYTE(v126) = 6;
      if ( v33 )
        break;
LABEL_67:
      v43 = v88;
      v84 = 0;
      v98 = v88;
      for ( k = v87; k != v43; k += 32 )
      {
        if ( v33 )
        {
          v45 = v104;
          v46 = v92;
          v47 = v33;
          do
          {
            if ( *((_DWORD *)k + 3) == *(_DWORD *)v46 && *v45 )
              ++v84;
            v46 += 4;
            v45 += 3;
            --v47;
          }
          while ( v47 );
          v43 = v88;
        }
      }
      memset(v114, 0, sizeof(v114));
      sub_620E56A0(v103, 0, &v102);
      LOBYTE(v126) = 7;
      v100 = 0;
      sub_620E53A0(v118, &v100);
      LOBYTE(v126) = 8;
      v48 = v85[55];
      v49 = v85 + 54;
      if ( v48 )
        v50 = (v85[56] - v48) / 36;
      else
        v50 = 0;
      if ( v50 >= v84 )
      {
        v52 = sub_620E55B0(v85 + 54);
        if ( v84 < v52 )
          sub_620E5EE0(v49[1] + 36 * v84, v49[2]);
      }
      else
      {
        if ( v48 )
          v51 = (v85[56] - v48) / 36;
        else
          v51 = 0;
        sub_620E5A10(v85[56], v84 - v51, v114);
      }
      LOBYTE(v126) = 6;
      sub_620E5490(v115);
      v84 = 0;
      if ( v87 != v98 )
      {
        v53 = v87 + 12;
        do
        {
          v54 = 0;
          v100 = 0;
          if ( v90 )
          {
            v55 = v104 + 2;
            v56 = 36 * v84;
            do
            {
              if ( *(_DWORD *)v53 == *(_DWORD *)&v92[4 * v54] && *(v55 - 2) )
              {
                v57 = v85[55];
                *(_DWORD *)(v57 + v56) = *((_DWORD *)v53 - 3);
                *(_DWORD *)(v57 + v56 + 4) = *((_DWORD *)v53 - 2);
                *(_DWORD *)(v57 + v56 + 8) = *(_DWORD *)v53;
                *(_DWORD *)(v57 + v56 + 12) = *(v55 - 1);
                *(_DWORD *)(v57 + v56 + 16) = *v55;
                v58 = v57 + v56 + 20;
                if ( (char *)v58 != v53 + 4 )
                {
                  v80 = *(_DWORD *)(v57 + v56 + 24);
                  v59 = (_DWORD *)sub_620E56D0(v111);
                  sub_620E5930(v112, *v59, v80);
                  *(_BYTE *)(v58 + 1) = v53[5];
                  sub_620E6A00(v53 + 4);
                }
                v81 = *v55;
                v79 = *(_DWORD *)v53;
                v78 = *((_DWORD *)v53 - 2);
                v77 = *((_DWORD *)v53 - 3);
                ++v84;
                v56 += 36;
                wsprintfA(v122, " : %d x %d (fmt:%d, stencil:%d)\r\n", v77, v78, v79, v81);
                Logging(v122);
                v1 = v99;
                v54 = v100;
              }
              ++v54;
              v55 += 3;
              v100 = v54;
            }
            while ( v54 < v90 );
          }
          v53 += 32;
        }
        while ( v53 - 12 != v98 );
      }
      v60 = v85;
      sub_620E3310(v85, (char *)v1 + 292, *((_DWORD *)v1 + 186));
      v61 = v104;
      if ( *v104 && (v60[3] & 0x80000) != 0 )
      {
        v60[53] = 1;
        v60[59] = ((unsigned int)~*((_DWORD *)v1 + 77) >> 3) & 1;
      }
      if ( v84 )
        ++*((_DWORD *)v1 + 80);
      sub_620E8C50(v61);
      v104 = 0;
      v105 = 0;
      v106 = 0;
      LOBYTE(v126) = 3;
      sub_620E8C50(v92);
      v62 = v101 + 1 < i;
      v92 = 0;
      v93 = 0;
      v94 = 0;
      ++v101;
      j += 1328;
      if ( !v62 )
        goto LABEL_103;
      v20 = v101;
    }
    v39 = (enum _D3DFORMAT *)v104;
    while ( 1 )
    {
      *v39 = D3DFMT_UNKNOWN;
      *((_DWORD *)v39 + 2) = 0;
      if ( (*(int (__stdcall **)(_DWORD, unsigned int, int, _DWORD, _DWORD, _DWORD))(**((_DWORD **)v1 + 93) + 36))(
             *((_DWORD *)v1 + 93),
             v20,
             1,
             *(_DWORD *)&v92[4 * v38],
             *(_DWORD *)&v92[4 * v38],
             0) >= 0 )
      {
        v40 = v85[7];
        if ( (v40 & 0x10000) != 0 )
        {
          if ( (v40 & 0x100000) != 0 )
          {
            *((_DWORD *)v39 + 1) = 84;
            *v39 = (*(int (__thiscall **)(CD3DFrame *, _DWORD *, int, _DWORD))(*(_DWORD *)v1 + 132))(
                     v1,
                     v85,
                     84,
                     *(_DWORD *)&v92[4 * v38]);
          }
          if ( *v39
            || (*((_DWORD *)v39 + 1) = 68,
                v41 = (*(int (__thiscall **)(CD3DFrame *, _DWORD *, int, _DWORD))(*(_DWORD *)v1 + 132))(
                        v1,
                        v85,
                        68,
                        *(_DWORD *)&v92[4 * v38]),
                (*v39 = v41) != D3DFMT_UNKNOWN) )
          {
LABEL_63:
            if ( *((_DWORD *)v1 + 169) )
              *v39 = CD3DFrame::FindDepthStencilFormat(
                       v1,
                       v20,
                       D3DDEVTYPE_HAL,
                       *(enum _D3DFORMAT *)&v92[4 * v38],
                       v39 + 2);
            goto LABEL_65;
          }
          *((_DWORD *)v39 + 1) = 132;
          *v39 = (*(int (__thiscall **)(CD3DFrame *, _DWORD *, int, _DWORD))(*(_DWORD *)v1 + 132))(
                   v1,
                   v85,
                   132,
                   *(_DWORD *)&v92[4 * v38]);
        }
        if ( *v39 )
          goto LABEL_63;
        *((_DWORD *)v39 + 1) = 36;
        v42 = (*(int (__thiscall **)(CD3DFrame *, _DWORD *, int, _DWORD))(*(_DWORD *)v1 + 132))(
                v1,
                v85,
                36,
                *(_DWORD *)&v92[4 * v38]);
        *v39 = v42;
        if ( v42 )
          goto LABEL_63;
      }
LABEL_65:
      ++v38;
      v39 += 3;
      if ( v38 >= v90 )
      {
        v33 = v90;
        goto LABEL_67;
      }
    }
  }
LABEL_103:
  if ( !*((_DWORD *)v1 + 80) )
  {
    Logging((const char *)dword_620FB3D0);
    v63 = v87;
    v126 = -1;
    v64 = v88;
    if ( v87 != v88 )
    {
      do
      {
        sub_620E5490(v63 + 16);
        v63 += 32;
      }
      while ( v63 != v64 );
LABEL_121:
      v63 = v87;
      goto LABEL_122;
    }
    goto LABEL_122;
  }
  v65 = 0;
  if ( !i )
  {
LABEL_114:
    Logging((const char *)dword_620FB394);
    v63 = v87;
    v126 = -1;
    v69 = v88;
    if ( v87 != v88 )
    {
      v70 = v87 + 16;
      do
      {
        v71 = 0;
        v82 = *(_DWORD *)sub_620E56E0(v112);
        v72 = (_DWORD *)sub_620E56D0(v111);
        sub_620E5930(&v98, *v72, v82);
        sub_620E5A00(*((_DWORD *)v70 + 1));
        *((_DWORD *)v70 + 1) = 0;
        *((_DWORD *)v70 + 3) = 0;
        std::_Lockit::_Lockit((std::_Lockit *)&v99);
        if ( !--dword_620FEEB4 )
        {
          v71 = dword_620FEEB0;
          dword_620FEEB0 = 0;
        }
        std::_Lockit::~_Lockit((std::_Lockit *)&v99);
        if ( v71 )
          sub_620E5A00(v71);
        v70 += 32;
      }
      while ( v70 - 16 != v69 );
      goto LABEL_121;
    }
LABEL_122:
    sub_620E8C50(v63);
    return 1375731708;
  }
  v66 = 0;
  v67 = *(_DWORD *)(*((_DWORD *)v1 + 79) + 4);
  while ( 1 )
  {
    v68 = *(_DWORD *)(v67 + v66 + 1304);
    if ( v68 )
    {
      if ( (*(_DWORD *)(v67 + v66 + 1308) - v68) / 36
        && ((*((_BYTE *)v1 + 308) & 8) != 0 || *(_DWORD *)(v67 + v66 + 1320)) )
      {
        break;
      }
    }
    ++v65;
    v66 += 1328;
    if ( v65 >= i )
      goto LABEL_114;
  }
  *((_DWORD *)v1 + 81) = v65;
  v73 = (_DWORD *)(*(_DWORD *)(v67 + v66 + 1304) + 36 * *(_DWORD *)(v67 + v66 + 1316));
  *((_DWORD *)v1 + 82) = v73;
  wsprintfA(v122, asc_620FB360, *v73, v73[1], v73[2], v73[4]);
  Logging(v122);
  Logging((const char *)dword_620FB340);
  v74 = v87;
  v126 = -1;
  v75 = v88;
  if ( v87 != v88 )
  {
    do
    {
      sub_620E5490(v74 + 16);
      v74 += 32;
    }
    while ( v74 != v75 );
    v74 = v87;
  }
  sub_620E8C50(v74);
  return 0;
}

/* ===== sub_620E31A0 ===== */
/* 620E31A0..620E328A  234 B */
void __thiscall sub_620E31A0(int this)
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
    v6 = dword_620FEEB0;
    v7 = (_DWORD *)v2[1];
    for ( i = v7; v7 != (_DWORD *)dword_620FEEB0; i = v7 )
    {
      sub_620E6AF0(v7[2]);
      v7 = (_DWORD *)*v7;
      sub_620E8C50(i);
      v6 = dword_620FEEB0;
    }
    *(_DWORD *)(*(_DWORD *)(this + 4) + 4) = v6;
    v8 = *(_DWORD **)(this + 4);
    *(_DWORD *)(this + 12) = 0;
    *v8 = v8;
    *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = *(_DWORD *)(this + 4);
    sub_620E56D0(v12);
  }
  else if ( v4 != v2 )
  {
    do
    {
      v9 = v4;
      sub_620E7270(&v11);
      sub_620E6600(v13, v9);
      v4 = v11;
    }
    while ( v11 != v2 );
  }
  sub_620E8C50(*(LPVOID *)(this + 4));
  *(_DWORD *)(this + 4) = 0;
  *(_DWORD *)(this + 12) = 0;
  v10 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&v11);
  if ( !--dword_620FEEB4 )
  {
    v10 = (void *)dword_620FEEB0;
    dword_620FEEB0 = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&v11);
  if ( v10 )
    sub_620E8C50(v10);
}

/* ===== sub_620E3290 ===== */
/* 620E3290..620E32C5  53 B */
int __fastcall sub_620E3290(int a1)
{
  int result; // eax

  result = a1;
  *(_DWORD *)(a1 + 212) = 0;
  *(_BYTE *)(a1 + 216) = HIBYTE(a1);
  *(_DWORD *)(a1 + 220) = 0;
  *(_DWORD *)(a1 + 224) = 0;
  *(_DWORD *)(a1 + 228) = 0;
  *(_DWORD *)(a1 + 232) = 0;
  *(_DWORD *)(a1 + 236) = 0;
  return result;
}

/* ===== sub_620E32D0 ===== */
/* 620E32D0..620E3304  52 B */
BOOL __stdcall sub_620E32D0(_DWORD *a1, _DWORD *a2)
{
  return *a1 == *a2 && a1[1] == a2[1] && a1[3] == a2[3];
}

/* ===== sub_620E3310 ===== */
/* 620E3310..620E3366  86 B */
int __cdecl sub_620E3310(int a1, int a2, int a3)
{
  int result; // eax

  result = a3;
  if ( a3 == 16 )
  {
    result = sub_620E33F0(a1, a2);
    if ( !result )
      return sub_620E3370(a1, a2);
  }
  else if ( a3 == 32 )
  {
    result = sub_620E3370(a1, a2);
    if ( !result )
      return sub_620E33F0(a1, a2);
  }
  return result;
}

/* ===== sub_620E3370 ===== */
/* 620E3370..620E33ED  125 B */
int __cdecl sub_620E3370(_DWORD *a1, _DWORD *a2)
{
  int v2; // eax
  unsigned int v3; // edx
  int v4; // ecx
  int i; // edi
  _DWORD *v6; // eax
  int v7; // eax

  v2 = a1[55];
  if ( v2 )
    v3 = (a1[56] - v2) / 36;
  else
    v3 = 0;
  v4 = 0;
  if ( !v3 )
    return 0;
  for ( i = 0; ; i += 36 )
  {
    v6 = (_DWORD *)(i + a1[55]);
    if ( *v6 == *a2 && v6[1] == a2[1] )
    {
      a1[58] = v4;
      v7 = v6[2];
      if ( v7 == 21 || v7 == 22 )
        break;
    }
    if ( ++v4 >= v3 )
      return 0;
  }
  return 1;
}

/* ===== sub_620E33F0 ===== */
/* 620E33F0..620E3472  130 B */
int __cdecl sub_620E33F0(_DWORD *a1, _DWORD *a2)
{
  int v2; // eax
  unsigned int v3; // edx
  int v4; // ecx
  int i; // edi
  _DWORD *v6; // eax
  int v7; // eax

  v2 = a1[55];
  if ( v2 )
    v3 = (a1[56] - v2) / 36;
  else
    v3 = 0;
  v4 = 0;
  if ( !v3 )
    return 0;
  for ( i = 0; ; i += 36 )
  {
    v6 = (_DWORD *)(i + a1[55]);
    if ( *v6 == *a2 && v6[1] == a2[1] )
    {
      a1[58] = v4;
      v7 = v6[2];
      if ( v7 == 23 || v7 == 24 || v7 == 25 )
        break;
    }
    if ( ++v4 >= v3 )
      return 0;
  }
  return 1;
}

/* ===== sub_620E3480 ===== */
/* 620E3480..620E34D2  82 B */
int __thiscall sub_620E3480(int this)
{
  int v2; // ebx
  int v3; // esi
  int v4; // edi
  int result; // eax

  v2 = *(_DWORD *)(this + 1308);
  v3 = *(_DWORD *)(this + 1304);
  if ( v3 != v2 )
  {
    v4 = v3 + 20;
    do
    {
      sub_620E5490(v4);
      v3 += 36;
      v4 += 36;
    }
    while ( v3 != v2 );
  }
  sub_620E8C50(*(LPVOID *)(this + 1304));
  result = 0;
  *(_DWORD *)(this + 1304) = 0;
  *(_DWORD *)(this + 1308) = 0;
  *(_DWORD *)(this + 1312) = 0;
  return result;
}

/* ===== sub_620E34E0 ===== */
/* 620E34E0..620E35CB  235 B */
void __thiscall sub_620E34E0(_DWORD *this)
{
  _DWORD *v1; // esi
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

  v1 = this + 4;
  v2 = (_DWORD *)this[5];
  v3 = this[7];
  v4 = (_DWORD *)*v2;
  v11 = (_DWORD *)*v2;
  if ( v3 )
  {
    v6 = dword_620FEEB0;
    v7 = (_DWORD *)v2[1];
    for ( i = v7; v7 != (_DWORD *)dword_620FEEB0; i = v7 )
    {
      sub_620E6AF0(v7[2]);
      v7 = (_DWORD *)*v7;
      sub_620E8C50(i);
      v6 = dword_620FEEB0;
    }
    *(_DWORD *)(v1[1] + 4) = v6;
    v8 = (_DWORD *)v1[1];
    v1[3] = 0;
    *v8 = v8;
    *(_DWORD *)(v1[1] + 8) = v1[1];
    sub_620E56D0(v12);
  }
  else if ( v4 != v2 )
  {
    do
    {
      v9 = v4;
      sub_620E7270(&v11);
      sub_620E6600(v13, v9);
      v4 = v11;
    }
    while ( v11 != v2 );
  }
  sub_620E8C50((LPVOID)v1[1]);
  v1[1] = 0;
  v1[3] = 0;
  v10 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&v11);
  if ( !--dword_620FEEB4 )
  {
    v10 = (void *)dword_620FEEB0;
    dword_620FEEB0 = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&v11);
  if ( v10 )
    sub_620E8C50(v10);
}

/* ===== sub_620E35D0 ===== */
/* 620E35D0..620E36BB  235 B */
void __thiscall sub_620E35D0(_DWORD *this)
{
  _DWORD *v1; // esi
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

  v1 = this + 5;
  v2 = (_DWORD *)this[6];
  v3 = this[8];
  v4 = (_DWORD *)*v2;
  v11 = (_DWORD *)*v2;
  if ( v3 )
  {
    v6 = dword_620FEEB0;
    v7 = (_DWORD *)v2[1];
    for ( i = v7; v7 != (_DWORD *)dword_620FEEB0; i = v7 )
    {
      sub_620E6AF0(v7[2]);
      v7 = (_DWORD *)*v7;
      sub_620E8C50(i);
      v6 = dword_620FEEB0;
    }
    *(_DWORD *)(v1[1] + 4) = v6;
    v8 = (_DWORD *)v1[1];
    v1[3] = 0;
    *v8 = v8;
    *(_DWORD *)(v1[1] + 8) = v1[1];
    sub_620E56D0(v12);
  }
  else if ( v4 != v2 )
  {
    do
    {
      v9 = v4;
      sub_620E7270(&v11);
      sub_620E6600(v13, v9);
      v4 = v11;
    }
    while ( v11 != v2 );
  }
  sub_620E8C50((LPVOID)v1[1]);
  v1[1] = 0;
  v1[3] = 0;
  v10 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&v11);
  if ( !--dword_620FEEB4 )
  {
    v10 = (void *)dword_620FEEB0;
    dword_620FEEB0 = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&v11);
  if ( v10 )
    sub_620E8C50(v10);
}

/* ===== ?FindDepthStencilFormat@CD3DFrame@@AAEHIW4_D3DDEVTYPE@@W4_D3DFORMAT@@PAW43@@Z ===== */
/* 620E36C0..620E3776  182 B */
int __thiscall CD3DFrame::FindDepthStencilFormat(
        CD3DFrame *this,
        unsigned int a2,
        enum _D3DDEVTYPE a3,
        enum _D3DFORMAT a4,
        enum _D3DFORMAT *a5)
{
  int *i; // esi
  int v7; // eax
  int v9; // [esp+34h] [ebp-4h]

  v9 = 0;
  for ( i = dword_620F7340;
        *((_DWORD *)this + 83) > (unsigned int)i[1]
     || *((_DWORD *)this + 84) > (unsigned int)i[2]
     || (*(int (__stdcall **)(_DWORD, unsigned int, enum _D3DDEVTYPE, enum _D3DFORMAT, int, int, int))(**((_DWORD **)this + 93) + 40))(
          *((_DWORD *)this + 93),
          a2,
          a3,
          a4,
          2,
          1,
          *i) < 0
     || (*(int (__stdcall **)(_DWORD, unsigned int, enum _D3DDEVTYPE, enum _D3DFORMAT, enum _D3DFORMAT, int))(**((_DWORD **)this + 93) + 48))(
          *((_DWORD *)this + 93),
          a2,
          a3,
          a4,
          a4,
          *i) < 0;
        i += 3 )
  {
    v7 = i[3];
    ++v9;
    if ( !v7 )
      return 0;
  }
  *a5 = dword_620F7340[3 * v9];
  return 1;
}

/* ===== ?ResetPresentParam@CD3DFrame@@IAEJXZ ===== */
/* 620E3780..620E38B4  308 B */
int __thiscall CD3DFrame::ResetPresentParam(CD3DFrame *this)
{
  _DWORD *v2; // ebp
  char *v3; // edi
  int v4; // edx
  int v5; // ecx
  int v6; // eax
  _DWORD *v7; // edx
  int *v8; // ebx
  int v9; // ecx
  int v10; // eax
  int v11; // ecx
  int v12; // ecx
  _DWORD *v13; // ebx
  int v14; // ecx
  int v15; // eax
  int v17; // eax
  int v18; // ecx
  char Buffer[260]; // [esp+10h] [ebp-104h] BYREF

  v2 = (_DWORD *)((char *)this + 380);
  v3 = (char *)this + 380;
  v4 = 1328 * *((_DWORD *)this + 81);
  v5 = *(_DWORD *)(*((_DWORD *)this + 79) + 4);
  v6 = *(_DWORD *)(v4 + v5 + 1316);
  v7 = (_DWORD *)(v5 + v4);
  v8 = (int *)(v7[326] + 36 * v6);
  memset(v3, 0, 0x34u);
  *((_DWORD *)this + 102) = v7[330];
  *((_DWORD *)this + 98) = 1;
  v9 = v7[331];
  *((_DWORD *)this + 100) = 1;
  v10 = *((_DWORD *)this + 169);
  *((_DWORD *)this + 99) = v9;
  *((_DWORD *)this + 103) = v10;
  v11 = v8[4];
  *((_DWORD *)this + 101) = *((_DWORD *)this + 68);
  LOBYTE(v10) = *((_BYTE *)this + 308);
  *((_DWORD *)this + 104) = v11;
  if ( (v10 & 8) != 0 )
  {
    v12 = *v8;
    v13 = v8 + 5;
    *v2 = v12;
    v14 = *((_DWORD *)this + 188);
    *((_DWORD *)this + 96) = *(v13 - 4);
    *((_DWORD *)this + 97) = *(v13 - 3);
    v15 = sub_620E38C0(v13, v14);
    *((_DWORD *)this + 106) = v15;
    sprintf(Buffer, &Format, v15);
    Logging(Buffer);
  }
  else
  {
    v17 = *((_DWORD *)this + 74);
    *v2 = *((_DWORD *)this + 73);
    *((_DWORD *)this + 96) = v17;
    v18 = v7[270];
    *((_DWORD *)this + 106) = 0;
    *((_DWORD *)this + 97) = v18;
  }
  return 0;
}

/* ===== sub_620E38C0 ===== */
/* 620E38C0..620E395D  157 B */
int __cdecl sub_620E38C0(_DWORD *a1, _DWORD *a2)
{
  _DWORD *v2; // eax
  _DWORD *v3; // esi
  _DWORD *v4; // edi
  int v6; // ecx
  int i; // eax
  _DWORD *v8; // eax
  _DWORD *v9; // ecx

  v2 = (_DWORD *)a1[1];
  a1 = v2;
  v3 = (_DWORD *)*v2;
  if ( v2 == (_DWORD *)*v2 )
    return 0;
  v4 = a2;
  while ( 1 )
  {
    a2 = v2;
    sub_620E6E40(&a2);
    if ( a2[3] <= (unsigned int)v4 )
      break;
    sub_620E6E40(&a1);
    v2 = a1;
    if ( a1 == v3 )
      return 0;
  }
  if ( a1 == v3 )
    return 0;
  if ( !a1[4] && *(_DWORD **)(a1[1] + 4) == a1 )
    return *(_DWORD *)(a1[2] + 12);
  v6 = *a1;
  if ( *a1 == dword_620FEEB0 )
  {
    v8 = (_DWORD *)a1[1];
    if ( a1 == (_DWORD *)*v8 )
    {
      do
      {
        v9 = v8;
        v8 = (_DWORD *)v8[1];
      }
      while ( v9 == (_DWORD *)*v8 );
    }
    return v8[3];
  }
  else
  {
    for ( i = *(_DWORD *)(v6 + 8); i != dword_620FEEB0; i = *(_DWORD *)(i + 8) )
      v6 = i;
    return *(_DWORD *)(v6 + 12);
  }
}

/* ===== ?InitDevice@CD3DFrame@@AAEJXZ ===== */
/* 620E3960..620E3BD7  631 B */
int __thiscall CD3DFrame::InitDevice(CD3DFrame *this)
{
  int v2; // eax
  int v3; // ecx
  int v4; // edi
  int v5; // ebx
  int v6; // eax
  struct IDirect3DDevice8 **v7; // edi
  int v8; // eax
  int v9; // ecx
  struct IDirect3DDevice8 *v10; // eax
  int v11; // ebx
  int v12; // eax
  int v14; // [esp+50h] [ebp-128h]
  int v15; // [esp+70h] [ebp-108h] BYREF
  char Buffer[260]; // [esp+74h] [ebp-104h] BYREF

  sprintf(Buffer, "CD3DFrame::InitDevice - %s\r\n", (const char *)dword_620FB4B4);
  Logging(Buffer);
  v2 = *((_DWORD *)this + 81);
  v3 = *(_DWORD *)(*((_DWORD *)this + 79) + 4);
  v4 = v3 + 1328 * v2 + 1084;
  v5 = *(_DWORD *)(v3 + 1328 * v2 + 1304) + 36 * *(_DWORD *)(v3 + 1328 * v2 + 1316);
  v6 = sub_620E3BE0(
         *((_DWORD *)this + 93),
         v2,
         1,
         *(_DWORD *)(v5 + 8),
         *(_DWORD *)(v3 + 1328 * v2 + 1320),
         *((_DWORD *)this + 190));
  *(_DWORD *)(v4 + 240) = v6;
  if ( v6 == 0x7FFFFFFF )
    return 1375731707;
  sprintf(Buffer, &byte_620FB488, v6);
  Logging(Buffer);
  CD3DFrame::AdjustWindow(this);
  CD3DFrame::ResetPresentParam(this);
  v7 = (struct IDirect3DDevice8 **)((char *)this + 376);
  if ( (*(int (__stdcall **)(_DWORD, _DWORD, int, _DWORD, _DWORD, char *, char *))(**((_DWORD **)this + 93) + 60))(
         *((_DWORD *)this + 93),
         *((_DWORD *)this + 81),
         1,
         *((_DWORD *)this + 68),
         *(_DWORD *)(v5 + 12),
         (char *)this + 380,
         (char *)this + 376) < 0 )
    return 1375731707;
  v8 = *((_DWORD *)this + 82);
  *((_DWORD *)this + 86) = 0;
  v9 = *(_DWORD *)(v8 + 16);
  v10 = *v7;
  *((_DWORD *)this + 88) = 0;
  v14 = (v9 != 0 ? 2 : 0) | 1;
  *((_DWORD *)this + 87) = v14;
  *((_DWORD *)this + 89) = 1065353216;
  *((_DWORD *)this + 90) = 0;
  (*(void (__stdcall **)(struct IDirect3DDevice8 *, _DWORD, _DWORD, int, _DWORD, int, _DWORD))(*(_DWORD *)v10 + 144))(
    v10,
    0,
    0,
    v14,
    0,
    1065353216,
    0);
  if ( (*(int (__stdcall **)(struct IDirect3DDevice8 *, _DWORD, _DWORD, _DWORD, _DWORD))(*(_DWORD *)*v7 + 60))(
         *v7,
         0,
         0,
         0,
         0) >= 0 )
    ++*((_DWORD *)this + 86);
  (*(void (__stdcall **)(struct IDirect3DDevice8 *, char *))(*(_DWORD *)*v7 + 28))(*v7, (char *)this + 432);
  *((_DWORD *)this + 85) = *(_DWORD *)(v5 + 12);
  (*(void (__stdcall **)(struct IDirect3DDevice8 *, _DWORD, _DWORD, int *))(*(_DWORD *)*v7 + 64))(*v7, 0, 0, &v15);
  (*(void (__stdcall **)(int, char *))(*(_DWORD *)v15 + 32))(v15, (char *)this + 644);
  (*(void (__stdcall **)(int))(*(_DWORD *)v15 + 8))(v15);
  v11 = (*(int (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 140))(this);
  if ( v11 || (v11 = (*(int (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 144))(this)) != 0 )
  {
    CD3DCursor::InvalidateDevice(*((CD3DCursor **)this + 78));
    (*(void (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 156))(this);
    (*(void (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 160))(this);
    if ( *v7 )
    {
      (*(void (__stdcall **)(struct IDirect3DDevice8 *))(*(_DWORD *)*v7 + 8))(*v7);
      *v7 = 0;
    }
    sprintf(Buffer, "CD3DFrame::InitDevice - %s\r\n", (const char *)dword_620FB478);
    Logging(Buffer);
    return v11;
  }
  else
  {
    CD3DCursor::ValidateDevice(*((CD3DCursor **)this + 78), *v7);
    v12 = *((_DWORD *)this + 77);
    LOBYTE(v12) = v12 | 4;
    *((_DWORD *)this + 77) = v12;
    sprintf(Buffer, "CD3DFrame::InitDevice - %s\r\n", (const char *)dword_620FB480);
    Logging(Buffer);
    return 0;
  }
}

/* ===== sub_620E3BE0 ===== */
/* 620E3BE0..620E3DFD  541 B */
int __cdecl sub_620E3BE0(int a1, int a2, int a3, int a4, int a5, int a6)
{
  switch ( a6 )
  {
    case 0:
      goto LABEL_32;
    case 2:
      goto LABEL_30;
    case 3:
      goto LABEL_28;
    case 4:
      goto LABEL_26;
    case 5:
      goto LABEL_24;
    case 6:
      goto LABEL_22;
    case 7:
      goto LABEL_20;
    case 8:
      goto LABEL_18;
    case 9:
      goto LABEL_16;
    case 10:
      goto LABEL_14;
    case 11:
      goto LABEL_12;
    case 12:
      goto LABEL_10;
    case 13:
      goto LABEL_8;
    case 14:
      goto LABEL_6;
    case 15:
      goto LABEL_4;
    case 16:
      if ( (*(int (__stdcall **)(int, int, int, int, int, int))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 16) >= 0 )
        return 16;
LABEL_4:
      if ( (*(int (__stdcall **)(int, int, int, int, int, int))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 15) >= 0 )
        return 15;
LABEL_6:
      if ( (*(int (__stdcall **)(int, int, int, int, int, int))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 14) >= 0 )
        return 14;
LABEL_8:
      if ( (*(int (__stdcall **)(int, int, int, int, int, int))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 13) >= 0 )
        return 13;
LABEL_10:
      if ( (*(int (__stdcall **)(int, int, int, int, int, int))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 12) >= 0 )
        return 12;
LABEL_12:
      if ( (*(int (__stdcall **)(int, int, int, int, int, int))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 11) >= 0 )
        return 11;
LABEL_14:
      if ( (*(int (__stdcall **)(int, int, int, int, int, int))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 10) >= 0 )
        return 10;
LABEL_16:
      if ( (*(int (__stdcall **)(int, int, int, int, int, int))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 9) >= 0 )
        return 9;
LABEL_18:
      if ( (*(int (__stdcall **)(int, int, int, int, int, int))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 8) >= 0 )
        return 8;
LABEL_20:
      if ( (*(int (__stdcall **)(int, int, int, int, int, int))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 7) >= 0 )
        return 7;
LABEL_22:
      if ( (*(int (__stdcall **)(int, int, int, int, int, int))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 6) >= 0 )
        return 6;
LABEL_24:
      if ( (*(int (__stdcall **)(int, int, int, int, int, int))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 5) >= 0 )
        return 5;
LABEL_26:
      if ( (*(int (__stdcall **)(int, int, int, int, int, int))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 4) >= 0 )
        return 4;
LABEL_28:
      if ( (*(int (__stdcall **)(int, int, int, int, int, int))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 3) >= 0 )
        return 3;
LABEL_30:
      if ( (*(int (__stdcall **)(int, int, int, int, int, int))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 2) >= 0 )
        return 2;
LABEL_32:
      if ( (*(int (__stdcall **)(int, int, int, int, int, _DWORD))(*(_DWORD *)a1 + 44))(a1, a2, a3, a4, a5, 0) >= 0 )
        return 0;
LABEL_34:
      Logging((const char *)dword_620FB4BC);
      return 0x7FFFFFFF;
    default:
      goto LABEL_34;
  }
}

/* ===== ?ToggleScreenMode@CD3DFrame@@IAEJXZ ===== */
/* 620E3E50..620E3FA7  343 B */
int __thiscall CD3DFrame::ToggleScreenMode(CD3DFrame *this)
{
  int v2; // eax
  int v3; // ecx
  _DWORD *v4; // edi
  int v5; // ebx
  int v6; // eax
  int result; // eax
  int v8; // eax
  unsigned int v9; // eax
  int v10; // eax
  int v11; // eax
  char Buffer[260]; // [esp+10h] [ebp-104h] BYREF

  v2 = *((_DWORD *)this + 81);
  v3 = *(_DWORD *)(*((_DWORD *)this + 79) + 4);
  v2 *= 1328;
  v4 = (_DWORD *)(v3 + v2 + 1084);
  v5 = *(_DWORD *)(v3 + v2 + 1304) + 36 * *(_DWORD *)(v3 + v2 + 1316);
  v6 = *((_DWORD *)this + 77);
  if ( (v6 & 8) != 0 && !v4[53] )
    return CD3DFrame::ForceWindowed(this);
  LOBYTE(v6) = v6 & 0xDD;
  *((_DWORD *)this + 77) = v6;
  Logging((const char *)dword_620FB530);
  v8 = *((_DWORD *)this + 77);
  if ( (v8 & 8) != 0 )
    LOBYTE(v8) = v8 & 0xF7;
  else
    LOBYTE(v8) = v8 | 8;
  *((_DWORD *)this + 77) = v8;
  v9 = ((unsigned int)~v8 >> 3) & 1;
  v4[59] = v9;
  v10 = sub_620E3BE0(
          *((_DWORD *)this + 93),
          *((_DWORD *)this + 81),
          1,
          *(_DWORD *)(v5 + 8),
          v9,
          *((_DWORD *)this + 190));
  v4[60] = v10;
  if ( v10 == 0x7FFFFFFF )
    return 1375731707;
  sprintf(Buffer, &byte_620FB488, v10);
  Logging(Buffer);
  CD3DFrame::AdjustWindow(this);
  CD3DFrame::ResetPresentParam(this);
  result = CD3DFrame::ResetDevice(this);
  if ( result )
  {
    if ( (*((_BYTE *)this + 308) & 8) == 0 )
      return CD3DFrame::ForceWindowed(this);
  }
  else
  {
    Logging((const char *)dword_620FB504);
    v11 = *((_DWORD *)this + 77);
    LOBYTE(v11) = v11 | 2;
    *((_DWORD *)this + 77) = v11;
    return 0;
  }
  return result;
}

/* ===== ?ResetScreenMode@CD3DFrame@@IAEJXZ ===== */
/* 620E3FB0..620E4054  164 B */
int __thiscall CD3DFrame::ResetScreenMode(CD3DFrame *this)
{
  int v2; // edi
  int v3; // eax
  int result; // eax
  int v5; // eax

  v2 = 1328 * *((_DWORD *)this + 81) + *(_DWORD *)(*((_DWORD *)this + 79) + 4) + 1084;
  v3 = *((_DWORD *)this + 77);
  LOBYTE(v3) = v3 & 0xDD;
  *((_DWORD *)this + 77) = v3;
  Logging((const char *)dword_620FB580);
  sub_620E3310(v2, (int)this + 292, *((_DWORD *)this + 186));
  CD3DFrame::AdjustWindow(this);
  CD3DFrame::ResetPresentParam(this);
  result = CD3DFrame::ResetDevice(this);
  if ( result )
  {
    if ( (*((_BYTE *)this + 308) & 8) == 0 )
      return CD3DFrame::ForceWindowed(this);
  }
  else
  {
    Logging((const char *)dword_620FB558);
    v5 = *((_DWORD *)this + 77);
    LOBYTE(v5) = v5 | 2;
    *((_DWORD *)this + 77) = v5;
    return 0;
  }
  return result;
}

/* ===== ?ResetDevice@CD3DFrame@@IAEJXZ ===== */
/* 620E4060..620E414D  237 B */
int __thiscall CD3DFrame::ResetDevice(CD3DFrame *this)
{
  int result; // eax
  int v3; // eax
  int v4; // eax
  HWND v5; // eax
  int v6; // [esp+20h] [ebp-4h] BYREF

  CD3DCursor::InvalidateDevice(*((CD3DCursor **)this + 78));
  result = (*(int (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 156))(this);
  if ( !result )
  {
    v3 = (*(int (__stdcall **)(_DWORD, char *))(**((_DWORD **)this + 94) + 56))(
           *((_DWORD *)this + 94),
           (char *)this + 380);
    if ( v3 >= 0 )
    {
      (*(void (__thiscall **)(_DWORD))(***((_DWORD ***)this + 191) + 4))(**((_DWORD **)this + 191));
      v4 = *((_DWORD *)this + 94);
      *((_DWORD *)this + 86) = 0;
      (*(void (__stdcall **)(int, _DWORD, _DWORD, int *))(*(_DWORD *)v4 + 64))(v4, 0, 0, &v6);
      (*(void (__stdcall **)(int, char *))(*(_DWORD *)v6 + 32))(v6, (char *)this + 644);
      (*(void (__stdcall **)(int))(*(_DWORD *)v6 + 8))(v6);
      result = (*(int (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 144))(this);
      if ( !result )
      {
        CD3DCursor::ValidateDevice(*((CD3DCursor **)this + 78), *((struct IDirect3DDevice8 **)this + 94));
        if ( this )
          v5 = (HWND)*((_DWORD *)this + 68);
        else
          v5 = 0;
        SetFocus(v5);
        SetActiveWindow(*((HWND *)this + 68));
        return 0;
      }
    }
    else if ( v3 == -2005532292 )
    {
      return 1375731706;
    }
    else
    {
      return v3 != 1375731705 ? -234881025 : 1375731705;
    }
  }
  return result;
}

/* ===== ?ForceWindowed@CD3DFrame@@AAEJXZ ===== */
/* 620E4150..620E4164  20 B */
int __thiscall CD3DFrame::ForceWindowed(CD3DFrame *this)
{
  Logging((const char *)dword_620FB5A4);
  return 1375731708;
}

/* ===== ?CleanupDevice@CD3DFrame@@AAEXXZ ===== */
/* 620E4170..620E4263  243 B */
void __thiscall CD3DFrame::CleanupDevice(CD3DFrame *this)
{
  int v2; // eax
  void *v3; // edi
  int v4; // eax
  int v5; // eax
  int v6; // eax
  int v7; // eax
  CHAR v8[260]; // [esp+Ch] [ebp-104h] BYREF

  v2 = *((_DWORD *)this + 94);
  *((_DWORD *)this + 77) &= 0xFFFFFFF9;
  if ( v2 )
  {
    CD3DCursor::InvalidateDevice(*((CD3DCursor **)this + 78));
    (*(void (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 156))(this);
    (*(void (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 160))(this);
  }
  v3 = (void *)*((_DWORD *)this + 78);
  if ( v3 )
  {
    CD3DCursor::~CD3DCursor(*((CD3DCursor **)this + 78));
    sub_620E8C50(v3);
    *((_DWORD *)this + 78) = 0;
  }
  v4 = *((_DWORD *)this + 94);
  if ( v4 )
  {
    v5 = (*(int (__stdcall **)(_DWORD))(*(_DWORD *)v4 + 8))(*((_DWORD *)this + 94));
    *((_DWORD *)this + 94) = 0;
    if ( v5 > 0 )
    {
      wsprintfA(v8, aCd3dframeClean, v5);
      Logging(v8);
    }
  }
  v6 = *((_DWORD *)this + 93);
  if ( v6 )
  {
    v7 = (*(int (__stdcall **)(_DWORD))(*(_DWORD *)v6 + 8))(*((_DWORD *)this + 93));
    *((_DWORD *)this + 93) = 0;
    if ( v7 > 0 )
    {
      wsprintfA(v8, aCd3dframeClean_0, v7);
      Logging(v8);
    }
  }
  (*(void (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 164))(this);
}

/* ===== ?UpdateFrame@CD3DFrame@@AAEJXZ ===== */
/* 620E4270..620E441E  430 B */
int __thiscall CD3DFrame::UpdateFrame(CD3DFrame *this)
{
  int v2; // eax
  int v3; // eax
  int result; // eax
  double v5; // st7
  double v6; // st6
  int v7; // edi
  int v8; // eax
  float v9; // [esp+20h] [ebp-8h]

  v2 = (*(int (__stdcall **)(_DWORD))(**((_DWORD **)this + 94) + 12))(*((_DWORD *)this + 94));
  if ( v2 < 0 )
  {
    if ( v2 != -2005530520 )
    {
      if ( v2 != -2005530519 )
        return 1375666176;
      if ( (*((_BYTE *)this + 308) & 8) == 0 )
      {
        v7 = 1328 * *((_DWORD *)this + 81) + *(_DWORD *)(*((_DWORD *)this + 79) + 4);
        (*(void (__stdcall **)(_DWORD, _DWORD, int))(**((_DWORD **)this + 93) + 32))(
          *((_DWORD *)this + 93),
          *((_DWORD *)this + 81),
          v7 + 1068);
        *((_DWORD *)this + 97) = *(_DWORD *)(v7 + 1080);
      }
      return CD3DFrame::ResetDevice(this);
    }
    v8 = *((_DWORD *)this + 77);
    LOBYTE(v8) = v8 & 0xDF;
    *((_DWORD *)this + 77) = v8;
    return 0;
  }
  v3 = *((_DWORD *)this + 77) | 0x20;
  *((_DWORD *)this + 77) = v3;
  if ( (v3 & 0x100) == 0 )
  {
    v9 = ((double (__thiscall *)(_DWORD))*(_DWORD *)(***((_DWORD ***)this + 191) + 16))(**((_DWORD **)this + 191));
    *((float *)this + 192) = v9;
    if ( 0.0 != v9 )
    {
      result = (*(int (__thiscall **)(CD3DFrame *, float))(*(_DWORD *)this + 148))(this, COERCE_FLOAT(LODWORD(v9)));
      if ( result )
        return result;
      CD3DCursor::Update(*((CD3DCursor **)this + 78), *((float *)this + 192));
      goto LABEL_6;
    }
    return 0;
  }
LABEL_6:
  if ( (*((_BYTE *)this + 308) & 0x10) == 0 )
  {
    result = CD3DFrame::RenderScene(this);
    if ( result )
      return result;
    if ( (*(int (__stdcall **)(_DWORD, _DWORD, _DWORD, _DWORD, _DWORD))(**((_DWORD **)this + 94) + 60))(
           *((_DWORD *)this + 94),
           0,
           0,
           0,
           0) >= 0 )
      ++*((_DWORD *)this + 86);
  }
  v5 = ((double (__thiscall *)(_DWORD))*(_DWORD *)(***((_DWORD ***)this + 191) + 20))(**((_DWORD **)this + 191));
  v6 = v5 - flt_620FEEA4;
  ++dword_620FEEA8;
  result = 0;
  if ( v6 >= 1.0 )
  {
    *((float *)this + 193) = (double)(unsigned int)dword_620FEEA8 / v6;
    dword_620FEEA8 = 0;
    flt_620FEEA4 = v5;
  }
  return result;
}

/* ===== ?AdjustWindow@CD3DFrame@@AAEJXZ ===== */
/* 620E4420..620E44F9  217 B */
int __thiscall CD3DFrame::AdjustWindow(CD3DFrame *this)
{
  DWORD v3; // eax
  LONG v4; // edx
  struct tagRECT Rect; // [esp+4h] [ebp-10h] BYREF

  if ( (*((_BYTE *)this + 308) & 8) != 0 )
  {
    SetWindowLongA(*((HWND *)this + 68), -16, *((_DWORD *)this + 71));
    SetWindowPos(*((HWND *)this + 68), HWND_MESSAGE|0x2, 0, 0, *((_DWORD *)this + 73), *((_DWORD *)this + 74), 0x50u);
  }
  else
  {
    SetWindowLongA(*((HWND *)this + 68), -16, *((_DWORD *)this + 70));
    v3 = *((_DWORD *)this + 70);
    v4 = *((_DWORD *)this + 74);
    Rect.right = *((_DWORD *)this + 73);
    Rect.left = 0;
    Rect.top = 0;
    Rect.bottom = v4;
    AdjustWindowRect(&Rect, v3, 1);
    SetWindowPos(
      *((HWND *)this + 68),
      (HWND)0xFFFFFFFE,
      *((_DWORD *)this + 75),
      *((_DWORD *)this + 76),
      Rect.right - Rect.left,
      Rect.bottom - Rect.top,
      0x50u);
  }
  return 0;
}

/* ===== ?IsFullScreen@CD3DFrame@@QBEHXZ ===== */
/* 620E4500..620E450D  13 B */
int __thiscall CD3DFrame::IsFullScreen(CD3DFrame *this)
{
  return (*((_DWORD *)this + 77) >> 3) & 1;
}

/* ===== ?PostClose@CD3DFrame@@UBEXXZ ===== */
/* 620E4510..620E4536  38 B */
void __thiscall CD3DFrame::PostClose(CD3DFrame *this)
{
  int v1; // eax

  v1 = *((_DWORD *)this + 77);
  if ( (v1 & 0x80u) == 0 )
  {
    LOBYTE(v1) = v1 | 0x80;
    *((_DWORD *)this + 77) = v1;
    PostMessageA(*((HWND *)this + 68), 0x10u, 0, 0);
  }
}

/* ===== ?SetDeviceClearParam@CD3DFrame@@QBEJKKMK@Z ===== */
/* 620E4540..620E45B2  114 B */
int __thiscall CD3DFrame::SetDeviceClearParam(
        CD3DFrame *this,
        unsigned int a2,
        unsigned int a3,
        float a4,
        unsigned int a5)
{
  int v5; // eax

  if ( a2 )
  {
    if ( (a2 & 7) != 0 )
    {
      *((_DWORD *)this + 87) = a2;
      *((_DWORD *)this + 88) = a3;
      *((float *)this + 89) = a4;
      *((_DWORD *)this + 90) = a5;
      return 0;
    }
    else
    {
      return -234881025;
    }
  }
  else
  {
    v5 = *(_DWORD *)(*((_DWORD *)this + 82) + 16);
    *((_DWORD *)this + 88) = 0;
    *((_DWORD *)this + 89) = 1065353216;
    *((_DWORD *)this + 90) = 0;
    *((_DWORD *)this + 87) = (v5 != 0 ? 2 : 0) | 1;
    return 0;
  }
}

/* ===== ?Run@CD3DFrame@@UAEJXZ ===== */
/* 620E45C0..620E479D  477 B */
int __thiscall CD3DFrame::Run(CD3DFrame *this)
{
  int updated; // ebp
  unsigned int v3; // ecx
  HACCEL v4; // eax
  int v5; // eax
  DWORD v6; // eax
  int v7; // eax
  HANDLE hHandle; // [esp+10h] [ebp-40h]
  void *v10; // [esp+14h] [ebp-3Ch]
  _BYTE v11[8]; // [esp+18h] [ebp-38h] BYREF
  struct tagPOINT Point; // [esp+20h] [ebp-30h] BYREF
  struct tagMSG Msg; // [esp+28h] [ebp-28h] BYREF
  int v14; // [esp+4Ch] [ebp-4h]

  ShowWindow(*((HWND *)this + 68), 1);
  memset(&Msg, 0, sizeof(Msg));
  updated = 0;
  CMMTimer::CMMTimer((CMMTimer *)v11);
  v3 = *((_DWORD *)this + 72);
  v14 = 0;
  v10 = 0;
  hHandle = 0;
  if ( v3 )
  {
    v10 = CMMTimer::SetTimerEvent((CMMTimer *)v11, 0x3E8 / v3, 0);
    hHandle = CMMTimer::GetEventHandle((CMMTimer *)v11, v10);
  }
  while ( Msg.message != 18 )
  {
    while ( PeekMessageA(&Msg, 0, 0, 0, 1u) )
    {
      v4 = (HACCEL)*((_DWORD *)this + 69);
      if ( !v4 || !TranslateAcceleratorA(*((HWND *)this + 68), v4, &Msg) )
      {
        TranslateMessage(&Msg);
        DispatchMessageA(&Msg);
      }
    }
    v5 = *((_DWORD *)this + 77);
    if ( (v5 & 4) == 0 || (v5 & 0x110) != 0 )
      v6 = 100;
    else
      v6 = 0;
    if ( !WaitForSingleObject(hHandle, v6) )
    {
      if ( !updated && ((*((_BYTE *)this + 308) & 2) == 0 || (updated = CD3DFrame::IntervalEvent(this)) == 0) )
      {
LABEL_19:
        v7 = *((_DWORD *)this + 77);
        if ( (v7 & 2) != 0 && (v7 & 0x110) == 0 )
        {
          GetCursorPos(&Point);
          ScreenToClient(*((HWND *)this + 68), &Point);
          CD3DCursor::SetCursorPos(*((CD3DCursor **)this + 78), &Point);
          updated = CD3DFrame::UpdateFrame(this);
          if ( updated )
            (*(void (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 128))(this);
        }
        continue;
      }
      (*(void (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 128))(this);
    }
    if ( !updated )
      goto LABEL_19;
  }
  CMMTimer::DeleteTimerEvent((CMMTimer *)v11, v10);
  *((_DWORD *)this + 68) = 0;
  v14 = -1;
  CMMTimer::~CMMTimer((CMMTimer *)v11);
  return updated;
}

/* ===== ?IntervalEvent@CD3DFrame@@AAEJXZ ===== */
/* 620E47A0..620E4907  359 B */
int __thiscall CD3DFrame::IntervalEvent(CD3DFrame *this)
{
  int v2; // eax
  double v3; // st7
  unsigned int v4; // ecx
  int v6; // edi
  int v7; // eax

  v2 = (*(int (__stdcall **)(_DWORD))(**((_DWORD **)this + 94) + 12))(*((_DWORD *)this + 94));
  if ( v2 < 0 )
  {
    if ( v2 == -2005530520 )
    {
      v7 = *((_DWORD *)this + 77);
      LOBYTE(v7) = v7 & 0xDF;
      *((_DWORD *)this + 77) = v7;
      return 0;
    }
    else if ( v2 == -2005530519 )
    {
      if ( (*((_BYTE *)this + 308) & 8) == 0 )
      {
        v6 = 1328 * *((_DWORD *)this + 81) + *(_DWORD *)(*((_DWORD *)this + 79) + 4);
        (*(void (__stdcall **)(_DWORD, _DWORD, int))(**((_DWORD **)this + 93) + 32))(
          *((_DWORD *)this + 93),
          *((_DWORD *)this + 81),
          v6 + 1068);
        *((_DWORD *)this + 97) = *(_DWORD *)(v6 + 1080);
      }
      return CD3DFrame::ResetDevice(this);
    }
    else
    {
      return 1375666176;
    }
  }
  else
  {
    *((_DWORD *)this + 77) |= 0x20u;
    if ( (byte_620FEE9C & 1) == 0 )
    {
      byte_620FEE9C |= 1u;
      flt_620FEEA0 = ((double (__thiscall *)(_DWORD))*(_DWORD *)(***((_DWORD ***)this + 191) + 12))(**((_DWORD **)this + 191));
    }
    v3 = ((double (__thiscall *)(_DWORD))*(_DWORD *)(***((_DWORD ***)this + 191) + 12))(**((_DWORD **)this + 191));
    v4 = 0;
    flt_620FEEAC = (v3 - flt_620FEEA0 - 1.0 / (double)*((unsigned int *)this + 72))
                 / (1.0
                  / (double)*((unsigned int *)this + 72))
                 + flt_620FEEAC;
    flt_620FEEA0 = v3;
    if ( flt_620FEEAC >= 1.0 )
    {
      v4 = (__int64)flt_620FEEAC;
      flt_620FEEAC = flt_620FEEAC - (double)v4;
    }
    return (*(int (__thiscall **)(CD3DFrame *, unsigned int))(*(_DWORD *)this + 168))(this, v4);
  }
}

/* ===== ?Pause@CD3DFrame@@QBEXH@Z ===== */
/* 620E4910..620E4934  36 B */
void __thiscall CD3DFrame::Pause(CD3DFrame *this, int a2)
{
  int v2; // eax

  v2 = *((_DWORD *)this + 77);
  if ( a2 )
    LOBYTE(v2) = v2 | 0x10;
  else
    LOBYTE(v2) = v2 & 0xEF;
  *((_DWORD *)this + 77) = v2;
}

/* ===== ?GetCurrentSurfaceNo@CD3DFrame@@IBEJXZ ===== */
/* 620E4940..620E4956  22 B */
unsigned int __thiscall CD3DFrame::GetCurrentSurfaceNo(CD3DFrame *this)
{
  return *((_DWORD *)this + 86) % (unsigned int)(*((_DWORD *)this + 98) + 1);
}

/* ===== ?RenderScene@CD3DFrame@@AAEJXZ ===== */
/* 620E4960..620E49D9  121 B */
int __thiscall CD3DFrame::RenderScene(CD3DFrame *this)
{
  int v2; // edi

  (*(void (__stdcall **)(_DWORD, _DWORD, _DWORD, _DWORD, _DWORD, _DWORD, _DWORD))(**((_DWORD **)this + 94) + 144))(
    *((_DWORD *)this + 94),
    0,
    0,
    *((_DWORD *)this + 87),
    *((_DWORD *)this + 88),
    *((_DWORD *)this + 89),
    *((_DWORD *)this + 90));
  if ( (*(int (__stdcall **)(_DWORD))(**((_DWORD **)this + 94) + 136))(*((_DWORD *)this + 94)) < 0 )
    return 1375666176;
  v2 = (*(int (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 152))(this);
  CD3DCursor::Render(*((CD3DCursor **)this + 78));
  (*(void (__stdcall **)(_DWORD))(**((_DWORD **)this + 94) + 140))(*((_DWORD *)this + 94));
  return v2;
}

/* ===== ?MsgProc@CD3DFrame@@EAEJPAUHWND__@@IIJ@Z ===== */
/* 620E49E0..620E50EC  1804 B */
int __thiscall CD3DFrame::MsgProc(CD3DFrame *this, HWND hWnd, UINT Msg, WPARAM wParam, unsigned int lParam)
{
  int v6; // eax
  int result; // eax
  UINT v8; // edx
  int v9; // eax
  int v10; // edx
  int v11; // eax
  char v12; // al
  LONG top; // ecx
  int v14; // eax
  char v15; // al
  int v16; // eax
  int v17; // eax
  struct tagRECT Rect; // [esp+10h] [ebp-10h] BYREF

  if ( Msg <= 0x16 )
  {
    if ( Msg == 22 )
    {
      (*(void (__thiscall **)(CD3DFrame *, WPARAM))(*(_DWORD *)this + 40))(this, wParam);
    }
    else
    {
      switch ( Msg )
      {
        case 1u:
          v10 = *(_DWORD *)this;
          *((_DWORD *)this + 68) = hWnd;
          return (*(int (__thiscall **)(CD3DFrame *, HWND, unsigned int))(v10 + 24))(this, hWnd, lParam);
        case 2u:
          if ( (*((_BYTE *)this + 308) & 2) != 0 )
          {
            (*(void (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 16))(this);
            CD3DFrame::CleanupDevice(this);
          }
          (*(void (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 28))(this);
          PostQuitMessage(0);
          return DefWindowProcA(hWnd, Msg, wParam, lParam);
        case 3u:
          if ( (*((_BYTE *)this + 308) & 8) == 0 )
          {
            GetWindowRect(*((HWND *)this + 68), &Rect);
            top = Rect.top;
            *((_DWORD *)this + 75) = Rect.left;
            *((_DWORD *)this + 76) = top;
          }
          return DefWindowProcA(hWnd, Msg, wParam, lParam);
        case 6u:
          if ( (*((_BYTE *)this + 308) & 2) == 0 )
            goto LABEL_70;
          v6 = this ? *((_DWORD *)this + 68) : 0;
          if ( lParam == v6 )
            goto LABEL_70;
          if ( (_WORD)wParam )
          {
            if ( (unsigned __int16)wParam > 2u )
              goto LABEL_70;
            CD3DCursor::FilpToGDICursor(*((CD3DCursor **)this + 78), 0);
            *((_DWORD *)this + 77) |= 4u;
            SystemParametersInfoA(0x17u, 2u, 0, 0);
            SystemParametersInfoA(0xBu, 5u, 0, 0);
            return 0;
          }
          else
          {
            CD3DCursor::FilpToGDICursor(*((CD3DCursor **)this + 78), 1);
            v8 = *((_DWORD *)this + 91);
            *((_DWORD *)this + 77) &= ~4u;
            SystemParametersInfoA(0x17u, v8, 0, 0);
            SystemParametersInfoA(0xBu, *((_DWORD *)this + 92), 0, 0);
            return 0;
          }
        case 7u:
          Logging(aWmSetfocus);
          if ( (*((_BYTE *)this + 308) & 2) != 0 )
          {
            v14 = this ? *((_DWORD *)this + 68) : 0;
            if ( wParam != v14 )
            {
              SystemParametersInfoA(0x17u, 2u, 0, 0);
              SystemParametersInfoA(0xBu, 5u, 0, 0);
              CD3DCursor::FilpToGDICursor(*((CD3DCursor **)this + 78), 0);
              v15 = *((_BYTE *)this + 308) | 4;
              *((_DWORD *)this + 77) |= 4u;
              if ( (v15 & 8) != 0 )
              {
                if ( IsIconic(*((HWND *)this + 68)) )
                  OpenIcon(hWnd);
              }
            }
          }
          return 0;
        case 8u:
          Logging(aWmKillfocus);
          if ( (*((_BYTE *)this + 308) & 2) != 0 )
          {
            v11 = this ? *((_DWORD *)this + 68) : 0;
            if ( wParam != v11 )
            {
              CD3DCursor::FilpToGDICursor(*((CD3DCursor **)this + 78), 1);
              v12 = *((_BYTE *)this + 308) & 0xFB;
              *((_DWORD *)this + 77) &= ~4u;
              if ( (v12 & 8) != 0 && !IsIconic(*((HWND *)this + 68)) )
                CloseWindow(hWnd);
              SystemParametersInfoA(0x17u, *((_DWORD *)this + 91), 0, 0);
              SystemParametersInfoA(0xBu, *((_DWORD *)this + 92), 0, 0);
            }
          }
          return 0;
        case 0xFu:
          if ( *((_DWORD *)this + 94) && (*((_BYTE *)this + 308) & 0x22) == 0x22 )
            (*(void (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 84))(this);
          return DefWindowProcA(hWnd, Msg, wParam, lParam);
        case 0x10u:
          if ( !(*(int (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 16))(this) )
          {
            v9 = *((_DWORD *)this + 77);
            LOBYTE(v9) = v9 & 0x7F;
            *((_DWORD *)this + 77) = v9;
            return 0;
          }
          CD3DFrame::CleanupDevice(this);
          break;
        case 0x11u:
          return (*(int (__thiscall **)(CD3DFrame *))(*(_DWORD *)this + 88))(this);
        default:
          goto LABEL_95;
      }
    }
    return DefWindowProcA(hWnd, Msg, wParam, lParam);
  }
  if ( Msg > 0x201 )
  {
    switch ( Msg )
    {
      case 0x202u:
        if ( (*((_BYTE *)this + 308) & 0x22) == 0x22 )
          (*(void (__thiscall **)(CD3DFrame *, WPARAM, _DWORD, _DWORD))(*(_DWORD *)this + 60))(
            this,
            wParam,
            (__int16)lParam,
            SHIWORD(lParam));
        goto LABEL_81;
      case 0x203u:
        if ( (*((_BYTE *)this + 308) & 0x22) == 0x22 )
          (*(void (__thiscall **)(CD3DFrame *, WPARAM, _DWORD, _DWORD))(*(_DWORD *)this + 52))(
            this,
            wParam,
            (__int16)lParam,
            SHIWORD(lParam));
        return DefWindowProcA(hWnd, Msg, wParam, lParam);
      case 0x204u:
        if ( (*((_BYTE *)this + 308) & 0x22) == 0x22 )
          (*(void (__thiscall **)(CD3DFrame *, WPARAM, _DWORD, _DWORD))(*(_DWORD *)this + 100))(
            this,
            wParam,
            (__int16)lParam,
            SHIWORD(lParam));
        return DefWindowProcA(hWnd, Msg, wParam, lParam);
      case 0x205u:
        if ( (*((_BYTE *)this + 308) & 0x22) == 0x22 )
          (*(void (__thiscall **)(CD3DFrame *, WPARAM, _DWORD, _DWORD))(*(_DWORD *)this + 104))(
            this,
            wParam,
            (__int16)lParam,
            SHIWORD(lParam));
        return DefWindowProcA(hWnd, Msg, wParam, lParam);
      case 0x206u:
        if ( (*((_BYTE *)this + 308) & 0x22) == 0x22 )
          (*(void (__thiscall **)(CD3DFrame *, WPARAM, _DWORD, _DWORD))(*(_DWORD *)this + 96))(
            this,
            wParam,
            (__int16)lParam,
            SHIWORD(lParam));
        return DefWindowProcA(hWnd, Msg, wParam, lParam);
      case 0x207u:
        if ( (*((_BYTE *)this + 308) & 0x22) == 0x22 )
          (*(void (__thiscall **)(CD3DFrame *, WPARAM, _DWORD, _DWORD))(*(_DWORD *)this + 72))(
            this,
            wParam,
            (__int16)lParam,
            SHIWORD(lParam));
        return DefWindowProcA(hWnd, Msg, wParam, lParam);
      case 0x208u:
        if ( (*((_BYTE *)this + 308) & 0x22) == 0x22 )
          (*(void (__thiscall **)(CD3DFrame *, WPARAM, _DWORD, _DWORD))(*(_DWORD *)this + 64))(
            this,
            wParam,
            (__int16)lParam,
            SHIWORD(lParam));
        return DefWindowProcA(hWnd, Msg, wParam, lParam);
      case 0x209u:
LABEL_81:
        if ( (*((_BYTE *)this + 308) & 0x22) == 0x22 )
          (*(void (__thiscall **)(CD3DFrame *, WPARAM, _DWORD, _DWORD))(*(_DWORD *)this + 68))(
            this,
            wParam,
            (__int16)lParam,
            SHIWORD(lParam));
        return DefWindowProcA(hWnd, Msg, wParam, lParam);
      case 0x20Au:
        if ( (*((_BYTE *)this + 308) & 0x22) == 0x22 )
          (*(void (__thiscall **)(CD3DFrame *, WPARAM, WPARAM, _DWORD, _DWORD))(*(_DWORD *)this + 76))(
            this,
            wParam,
            HIWORD(wParam),
            (__int16)lParam,
            SHIWORD(lParam));
        return DefWindowProcA(hWnd, Msg, wParam, lParam);
      case 0x233u:
        (*(void (__thiscall **)(CD3DFrame *, WPARAM))(*(_DWORD *)this + 36))(this, wParam);
        return 0;
      default:
LABEL_95:
        if ( Msg < 0x400 || Msg > 0x7FFF )
        {
          if ( Msg >= 0x8000 && Msg <= 0xBFFF )
            (*(void (__thiscall **)(CD3DFrame *, UINT, WPARAM, unsigned int))(*(_DWORD *)this + 8))(
              this,
              Msg,
              wParam,
              lParam);
        }
        else
        {
          (*(void (__thiscall **)(CD3DFrame *, UINT, WPARAM, unsigned int))(*(_DWORD *)this + 116))(
            this,
            Msg,
            wParam,
            lParam);
        }
        return DefWindowProcA(hWnd, Msg, wParam, lParam);
    }
  }
  if ( Msg == 513 )
  {
    if ( (*((_BYTE *)this + 308) & 0x22) == 0x22 )
      (*(void (__thiscall **)(CD3DFrame *, WPARAM, _DWORD, _DWORD))(*(_DWORD *)this + 56))(
        this,
        wParam,
        (__int16)lParam,
        SHIWORD(lParam));
    return DefWindowProcA(hWnd, Msg, wParam, lParam);
  }
  if ( Msg <= 0x104 )
  {
    if ( Msg != 260 )
    {
      switch ( Msg )
      {
        case 0x1Cu:
          goto LABEL_70;
        case 0x7Eu:
          if ( (*((_BYTE *)this + 308) & 2) != 0 )
            (*(void (__thiscall **)(CD3DFrame *, WPARAM, _DWORD, unsigned int))(*(_DWORD *)this + 32))(
              this,
              wParam,
              (unsigned __int16)lParam,
              HIWORD(lParam));
          return DefWindowProcA(hWnd, Msg, wParam, lParam);
        case 0x100u:
          if ( (*((_BYTE *)this + 308) & 0x22) == 0x22 )
            (*(void (__thiscall **)(CD3DFrame *, WPARAM, unsigned int))(*(_DWORD *)this + 44))(this, wParam, lParam);
          return DefWindowProcA(hWnd, Msg, wParam, lParam);
        case 0x101u:
          if ( (*((_BYTE *)this + 308) & 0x22) == 0x22 )
            (*(void (__thiscall **)(CD3DFrame *, WPARAM, unsigned int))(*(_DWORD *)this + 48))(this, wParam, lParam);
          return DefWindowProcA(hWnd, Msg, wParam, lParam);
        case 0x102u:
          if ( (*((_BYTE *)this + 308) & 0x22) == 0x22 )
            (*(void (__thiscall **)(CD3DFrame *, WPARAM, unsigned int))(*(_DWORD *)this + 12))(this, wParam, lParam);
          return DefWindowProcA(hWnd, Msg, wParam, lParam);
        default:
          goto LABEL_95;
      }
    }
    (*(void (__thiscall **)(CD3DFrame *, WPARAM, unsigned int))(*(_DWORD *)this + 108))(this, wParam, lParam);
    return DefWindowProcA(hWnd, Msg, wParam, lParam);
  }
  switch ( Msg )
  {
    case 0x105u:
      (*(void (__thiscall **)(CD3DFrame *, WPARAM, unsigned int))(*(_DWORD *)this + 112))(this, wParam, lParam);
      return DefWindowProcA(hWnd, Msg, wParam, lParam);
    case 0x111u:
      if ( (*((_BYTE *)this + 308) & 2) != 0 )
        (*(void (__thiscall **)(CD3DFrame *, WPARAM, unsigned int))(*(_DWORD *)this + 20))(this, wParam, lParam);
      return DefWindowProcA(hWnd, Msg, wParam, lParam);
    case 0x112u:
      if ( wParam == 61472 )
      {
        v17 = *((_DWORD *)this + 77);
        BYTE1(v17) |= 1u;
        *((_DWORD *)this + 77) = v17;
        return DefWindowProcA(hWnd, Msg, wParam, lParam);
      }
      if ( wParam != 61696 )
      {
        if ( wParam == 61728 )
        {
          v16 = *((_DWORD *)this + 77);
          BYTE1(v16) &= ~1u;
          *((_DWORD *)this + 77) = v16;
        }
        return DefWindowProcA(hWnd, Msg, wParam, lParam);
      }
      if ( GetMenu(*((HWND *)this + 68)) )
        return DefWindowProcA(hWnd, Msg, wParam, lParam);
LABEL_70:
      result = 0;
      break;
    case 0x200u:
      if ( (*((_BYTE *)this + 308) & 0x22) == 0x22 )
        (*(void (__thiscall **)(CD3DFrame *, WPARAM, _DWORD, _DWORD))(*(_DWORD *)this + 80))(
          this,
          wParam,
          (__int16)lParam,
          SHIWORD(lParam));
      return DefWindowProcA(hWnd, Msg, wParam, lParam);
    default:
      goto LABEL_95;
  }
  return result;
}

/* ===== sub_620E53A0 ===== */
/* 620E53A0..620E548A  234 B */
int __thiscall sub_620E53A0(int this, int a2, _DWORD *a3)
{
  _DWORD *v3; // edx
  _DWORD *v4; // ebp
  _DWORD *v5; // esi
  _DWORD *v6; // edi
  bool v7; // al
  int v8; // ecx
  int result; // eax
  _DWORD *v10; // ecx
  int v11; // ecx
  _BYTE v12[4]; // [esp+10h] [ebp-4h] BYREF

  v3 = *(_DWORD **)(this + 4);
  v4 = a3;
  v5 = (_DWORD *)v3[1];
  v6 = v3;
  v7 = 1;
  while ( v5 != (_DWORD *)dword_620FEEB0 )
  {
    v6 = v5;
    v7 = *a3 < v5[3];
    if ( *a3 >= v5[3] )
      v5 = (_DWORD *)v5[2];
    else
      v5 = (_DWORD *)*v5;
  }
  if ( *(_BYTE *)(this + 8) )
  {
    v8 = *(_DWORD *)sub_620E6BD0(v12, v5, v6, a3);
    result = a2;
    *(_DWORD *)a2 = v8;
    *(_BYTE *)(a2 + 4) = 1;
    return result;
  }
  v10 = v6;
  a3 = v6;
  if ( v7 )
  {
    if ( v6 == (_DWORD *)*v3 )
    {
LABEL_10:
      v11 = *(_DWORD *)sub_620E6BD0(v12, v5, v6, v4);
      result = a2;
      *(_DWORD *)a2 = v11;
      *(_BYTE *)(a2 + 4) = 1;
      return result;
    }
    sub_620E6E40(&a3);
    v10 = a3;
  }
  if ( v10[3] < *v4 )
    goto LABEL_10;
  result = a2;
  *(_DWORD *)a2 = v10;
  *(_BYTE *)(a2 + 4) = 0;
  return result;
}

/* ===== sub_620E5490 ===== */
/* 620E5490..620E556E  222 B */
void __thiscall sub_620E5490(int this)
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
    v6 = dword_620FEEB0;
    v7 = (_DWORD *)v2[1];
    for ( i = v7; v7 != (_DWORD *)dword_620FEEB0; i = v7 )
    {
      sub_620E6AF0(v7[2]);
      v7 = (_DWORD *)*v7;
      sub_620E8C50(i);
      v6 = dword_620FEEB0;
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
      sub_620E7270(&v11);
      sub_620E6600(v12, v9);
      v4 = v11;
    }
    while ( v11 != v2 );
  }
  sub_620E8C50(*(LPVOID *)(this + 4));
  *(_DWORD *)(this + 4) = 0;
  *(_DWORD *)(this + 12) = 0;
  v10 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&v11);
  if ( !--dword_620FEEB4 )
  {
    v10 = (void *)dword_620FEEB0;
    dword_620FEEB0 = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&v11);
  if ( v10 )
    sub_620E8C50(v10);
}

/* ===== sub_620E5570 ===== */
/* 620E5570..620E55A8  56 B */
int __thiscall sub_620E5570(int this)
{
  _DWORD *v2; // ebx
  _DWORD *i; // esi
  int result; // eax

  v2 = *(_DWORD **)(this + 8);
  for ( i = *(_DWORD **)(this + 4); i != v2; i += 9 )
    sub_620E35D0(i);
  sub_620E8C50(*(LPVOID *)(this + 4));
  result = 0;
  *(_DWORD *)(this + 4) = 0;
  *(_DWORD *)(this + 8) = 0;
  *(_DWORD *)(this + 12) = 0;
  return result;
}

/* ===== sub_620E55B0 ===== */
/* 620E55B0..620E55D1  33 B */
int __thiscall sub_620E55B0(_DWORD *this)
{
  int result; // eax

  result = this[1];
  if ( result )
    return (this[2] - result) / 36;
  return result;
}

/* ===== sub_620E55E0 ===== */
/* 620E55E0..620E5618  56 B */
int __thiscall sub_620E55E0(int this)
{
  _DWORD *v2; // ebx
  _DWORD *i; // esi
  int result; // eax

  v2 = *(_DWORD **)(this + 8);
  for ( i = *(_DWORD **)(this + 4); i != v2; i += 8 )
    sub_620E34E0(i);
  sub_620E8C50(*(LPVOID *)(this + 4));
  result = 0;
  *(_DWORD *)(this + 4) = 0;
  *(_DWORD *)(this + 8) = 0;
  *(_DWORD *)(this + 12) = 0;
  return result;
}

/* ===== sub_620E5650 ===== */
/* 620E5650..620E5663  19 B */
int __thiscall sub_620E5650(_DWORD *this)
{
  int v1; // edx

  v1 = this[1];
  if ( v1 )
    return (this[2] - v1) >> 2;
  else
    return 0;
}

/* ===== sub_620E56A0 ===== */
/* 620E56A0..620E56C8  40 B */
_BYTE *__thiscall sub_620E56A0(_BYTE *this, char *a2, char a3, _BYTE *a4)
{
  char v5; // al

  *this = *a4;
  v5 = *a2;
  this[8] = a3;
  this[1] = v5;
  sub_620E6B30(this);
  return this;
}

/* ===== sub_620E56D0 ===== */
/* 620E56D0..620E56DE  14 B */
_DWORD *__thiscall sub_620E56D0(_DWORD **this, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a2;
  *a2 = *this[1];
  return result;
}

/* ===== sub_620E56E0 ===== */
/* 620E56E0..620E56EC  12 B */
_DWORD *__thiscall sub_620E56E0(_DWORD *this, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a2;
  *a2 = this[1];
  return result;
}

/* ===== sub_620E56F0 ===== */
/* 620E56F0..620E592E  574 B */
int __thiscall sub_620E56F0(int this, int a2, _DWORD *a3)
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
  while ( v8 != (_DWORD *)dword_620FEEB0 )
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
    v9 = (_DWORD *)sub_620E7220(v7, 0);
    a3 = v9;
    *v9 = dword_620FEEB0;
    v9[2] = dword_620FEEB0;
    sub_620E72C0(v9 + 3, v4);
    v10 = *(_DWORD **)(this + 4);
    ++*(_DWORD *)(this + 12);
    if ( v7 == v10 || v8 != (_DWORD *)dword_620FEEB0 || *v4 < v7[3] )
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
            sub_620E7140(v16);
          }
          *(_DWORD *)(v15[1] + 16) = 1;
          *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 16) = 0;
          sub_620E71C0(*(_DWORD *)(v15[1] + 4));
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
          sub_620E71C0(v16);
        }
        *(_DWORD *)(v15[1] + 16) = 1;
        *(_DWORD *)(*(_DWORD *)(v15[1] + 4) + 16) = 0;
        sub_620E7140(*(_DWORD *)(v15[1] + 4));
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
        v22 = *(_DWORD *)sub_620E6BD0(&a3, v8, v7, a3);
        result = a2;
        *(_DWORD *)a2 = v22;
        *(_BYTE *)(a2 + 4) = 1;
        return result;
      }
      sub_620E6E40(&v24);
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
      v23 = *(_DWORD *)sub_620E6BD0(&a3, v8, v7, v4);
      result = a2;
      *(_DWORD *)a2 = v23;
      *(_BYTE *)(a2 + 4) = 1;
    }
  }
  return result;
}

/* ===== sub_620E5930 ===== */
/* 620E5930..620E59FE  206 B */
_DWORD *__thiscall sub_620E5930(_DWORD *this, _DWORD *a2, _DWORD *a3, _DWORD *a4)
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
  _DWORD *i; // eax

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
      if ( v5[2] == dword_620FEEB0 )
      {
        for ( i = (_DWORD *)v5[1]; v5 == (_DWORD *)i[2]; i = (_DWORD *)i[1] )
          v5 = i;
        if ( (_DWORD *)v5[2] == i )
          goto LABEL_14;
      }
      else
      {
        i = (_DWORD *)sub_620E71A0(v5[2]);
      }
      v5 = i;
LABEL_14:
      sub_620E6600(&a4, v13);
      if ( v5 == v4 )
        goto LABEL_15;
    }
  }
  v8 = (_DWORD *)v7[1];
  v9 = dword_620FEEB0;
  for ( j = v8; j != (_DWORD *)dword_620FEEB0; v8 = j )
  {
    sub_620E6AF0(j[2]);
    j = (_DWORD *)*j;
    sub_620E8C50(v8);
    v9 = dword_620FEEB0;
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

/* ===== sub_620E5A00 ===== */
/* 620E5A00..620E5A0E  14 B */
int __stdcall sub_620E5A00(void *a1)
{
  return sub_620E8C50(a1);
}

/* ===== sub_620E5A10 ===== */
/* 620E5A10..620E5D53  835 B */
unsigned int __thiscall sub_620E5A10(_DWORD *this, char *a2, unsigned int a3, _DWORD *a4)
{
  char *v4; // esi
  unsigned int v5; // edi
  int v6; // ecx
  unsigned int v7; // ebx
  int v8; // edx
  unsigned int v9; // eax
  int v10; // ebp
  char *i; // esi
  int j; // esi
  char *v13; // esi
  unsigned int v14; // eax
  char *v15; // ebp
  _DWORD *v16; // ebp
  _DWORD *k; // esi
  unsigned int result; // eax
  int v19; // ecx
  int v20; // kr00_4
  char *v22; // ebp
  int v23; // esi
  bool v24; // zf
  unsigned int v25; // edi
  unsigned int v26; // eax
  unsigned int v28; // ebp
  _DWORD *v29; // ecx
  _DWORD *v30; // esi
  char *v31; // edi
  int v32; // ebp
  int v33; // edi
  char *v34; // esi
  _DWORD *v35; // esi
  _DWORD *v36; // [esp+10h] [ebp-Ch]
  unsigned int v37; // [esp+14h] [ebp-8h]
  int v38; // [esp+18h] [ebp-4h]
  unsigned int v39; // [esp+20h] [ebp+4h]
  int v40; // [esp+20h] [ebp+4h]
  int v41; // [esp+20h] [ebp+4h]
  char *v42; // [esp+24h] [ebp+8h]
  char *v43; // [esp+24h] [ebp+8h]
  char *v44; // [esp+28h] [ebp+Ch]

  v4 = (char *)this[2];
  v5 = a3;
  v36 = this;
  if ( (this[3] - (int)v4) / 36 >= a3 )
  {
    result = (unsigned int)((unsigned __int64)(954437177LL * (v4 - a2)) >> 32) >> 31;
    if ( (v4 - a2) / 36 >= a3 )
    {
      if ( a3 )
      {
        result = 36 * a3;
        v31 = &v4[-36 * a3];
        v32 = this[2];
        v41 = 36 * a3;
        if ( v31 != v4 )
        {
          do
          {
            sub_620E72E0(v32, v31);
            v31 += 36;
            v32 += 36;
          }
          while ( v31 != v4 );
          this = v36;
          result = 36 * a3;
        }
        v33 = this[2];
        v34 = (char *)(v33 - result);
        if ( a2 != (char *)(v33 - result) )
        {
          do
          {
            v34 -= 36;
            v33 -= 36;
            sub_620E7880(v34);
          }
          while ( v34 != a2 );
          this = v36;
          result = 36 * a3;
        }
        v43 = &a2[result];
        if ( a2 != &a2[result] )
        {
          v35 = a2 + 8;
          do
          {
            *(v35 - 2) = *a4;
            *(v35 - 1) = a4[1];
            *v35 = a4[2];
            v35[1] = a4[3];
            v35[2] = a4[4];
            sub_620E5D60(a4 + 5);
            v35 += 9;
          }
          while ( v35 - 2 != (_DWORD *)v43 );
          this = v36;
          result = v41;
        }
        this[2] += result;
      }
    }
    else
    {
      v22 = a2;
      v40 = 36 * a3;
      if ( a2 != v4 )
      {
        v42 = &a2[36 * a3];
        do
        {
          sub_620E72E0(v42, v22);
          v22 += 36;
          v42 += 36;
        }
        while ( v22 != v4 );
        this = v36;
      }
      v23 = this[2];
      v25 = v5 - (v23 - (int)a2) / 36;
      v24 = v25 == 0;
      v26 = v25;
      if ( !v24 )
      {
        v28 = v26;
        do
        {
          sub_620E72E0(v23, a4);
          v23 += 36;
          --v28;
        }
        while ( v28 );
      }
      v29 = v36;
      v44 = (char *)v36[2];
      if ( a2 != v44 )
      {
        v30 = a2 + 8;
        do
        {
          *(v30 - 2) = *a4;
          *(v30 - 1) = a4[1];
          *v30 = a4[2];
          v30[1] = a4[3];
          v30[2] = a4[4];
          sub_620E5D60(a4 + 5);
          v30 += 9;
        }
        while ( v30 - 2 != (_DWORD *)v44 );
        v29 = v36;
      }
      result = v40 + v29[2];
      v29[2] = result;
    }
  }
  else
  {
    v6 = this[1];
    if ( !v6 || (v7 = (int)&v4[-v6] / 36, a3 >= v7) )
      v7 = a3;
    if ( v6 )
      v8 = (int)&v4[-v6] / 36;
    else
      v8 = 0;
    v9 = v8 + v7;
    v37 = v8 + v7;
    if ( (int)(v8 + v7) < 0 )
      v9 = 0;
    v38 = sub_620E8C20(36 * v9);
    v10 = v38;
    for ( i = (char *)v36[1]; i != a2; v10 += 36 )
    {
      sub_620E72E0(v10, i);
      i += 36;
    }
    for ( j = v10; a3; --a3 )
    {
      sub_620E72E0(j, a4);
      j += 36;
    }
    v13 = a2;
    v14 = v10 + 36 * v5;
    v15 = (char *)v36[2];
    if ( a2 != v15 )
    {
      v39 = v14;
      do
      {
        sub_620E72E0(v39, v13);
        v13 += 36;
        v39 += 36;
      }
      while ( v13 != v15 );
    }
    v16 = (_DWORD *)v36[2];
    for ( k = (_DWORD *)v36[1]; k != v16; k += 9 )
      sub_620E35D0(k);
    sub_620E8C50((LPVOID)v36[1]);
    result = v36[1];
    v36[3] = v38 + 36 * v37;
    if ( result )
    {
      v19 = v36[2];
      v36[1] = v38;
      v20 = v19 - result;
      result = (unsigned int)((unsigned __int64)(954437177LL * (int)(v19 - result)) >> 32) >> 31;
      v5 += v20 / 36;
    }
    else
    {
      v36[1] = v38;
    }
    v36[2] = v38 + 36 * v5;
  }
  return result;
}

/* ===== sub_620E5D60 ===== */
/* 620E5D60..620E5ED2  370 B */
int __thiscall sub_620E5D60(int this, int a2)
{
  int v2; // ebx
  _DWORD *v4; // edi
  int v5; // ecx
  _DWORD *v6; // eax
  void *i; // ebp
  int v8; // eax
  _DWORD *v9; // edi
  _DWORD *v10; // eax
  _DWORD *v11; // ebp
  int *v12; // ebp
  int v13; // eax
  _DWORD *v14; // edi
  _DWORD *v15; // ebx
  _DWORD *v16; // ecx
  _DWORD *v17; // edx
  _DWORD **v18; // eax
  _DWORD *j; // ecx
  int v20; // edx
  int v21; // ecx
  int k; // eax
  int result; // eax
  _DWORD *v24; // [esp+Ch] [ebp-8h] BYREF
  char v25[4]; // [esp+10h] [ebp-4h] BYREF

  v2 = a2;
  if ( this == a2 )
    return this;
  v4 = *(_DWORD **)(this + 4);
  v5 = *(_DWORD *)(this + 12);
  v6 = (_DWORD *)*v4;
  v24 = (_DWORD *)*v4;
  if ( v5 )
  {
    v8 = dword_620FEEB0;
    v9 = (_DWORD *)v4[1];
    for ( i = v9; v9 != (_DWORD *)dword_620FEEB0; i = v9 )
    {
      sub_620E6AF0(v9[2]);
      v9 = (_DWORD *)*v9;
      sub_620E8C50(i);
      v8 = dword_620FEEB0;
    }
    *(_DWORD *)(*(_DWORD *)(this + 4) + 4) = v8;
    v10 = *(_DWORD **)(this + 4);
    *(_DWORD *)(this + 12) = 0;
    *v10 = v10;
    *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = *(_DWORD *)(this + 4);
  }
  else if ( v6 != v4 )
  {
    do
    {
      v11 = v6;
      sub_620E7270(&v24);
      sub_620E6600(v25, v11);
      v6 = v24;
    }
    while ( v24 != v4 );
  }
  v12 = *(int **)(this + 4);
  *(_BYTE *)(this + 1) = *(_BYTE *)(a2 + 1);
  v13 = dword_620FEEB0;
  v24 = *(_DWORD **)(*(_DWORD *)(a2 + 4) + 4);
  v14 = v24;
  if ( v24 != (_DWORD *)dword_620FEEB0 )
  {
    do
    {
      v15 = (_DWORD *)sub_620E7220(v12, v14[4]);
      if ( v24 == v14 )
        v24 = v15;
      v15[2] = sub_620E70B0(v14[2], v15);
      sub_620E72C0(v15 + 3, v14 + 3);
      *v12 = (int)v15;
      v14 = (_DWORD *)*v14;
      v13 = dword_620FEEB0;
      v12 = v15;
    }
    while ( v14 != (_DWORD *)dword_620FEEB0 );
    v2 = a2;
  }
  v16 = v24;
  *v12 = v13;
  *(_DWORD *)(*(_DWORD *)(this + 4) + 4) = v16;
  *(_DWORD *)(this + 12) = *(_DWORD *)(v2 + 12);
  v17 = *(_DWORD **)(this + 4);
  v18 = (_DWORD **)v17[1];
  if ( v18 == (_DWORD **)dword_620FEEB0 )
  {
    *v17 = v17;
    *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = *(_DWORD *)(this + 4);
    return this;
  }
  for ( j = *v18; j != (_DWORD *)dword_620FEEB0; j = (_DWORD *)*j )
    v18 = (_DWORD **)j;
  *v17 = v18;
  v20 = *(_DWORD *)(this + 4);
  v21 = *(_DWORD *)(v20 + 4);
  for ( k = *(_DWORD *)(v21 + 8); k != dword_620FEEB0; k = *(_DWORD *)(k + 8) )
    v21 = k;
  result = this;
  *(_DWORD *)(v20 + 8) = v21;
  return result;
}

/* ===== sub_620E5EE0 ===== */
/* 620E5EE0..620E5FA6  198 B */
int __thiscall sub_620E5EE0(_DWORD *this, int a2, int a3)
{
  int result; // eax
  _DWORD *v4; // ebx
  int v5; // ecx
  _DWORD *v6; // ebp
  int v7; // edi
  _DWORD ***v8; // esi
  _DWORD *v9; // edi
  _DWORD *v10; // esi
  _DWORD *v11; // [esp+10h] [ebp-8h]
  int v12; // [esp+14h] [ebp-4h]

  result = a2;
  v4 = this;
  v5 = this[2];
  v11 = v4;
  v12 = v5;
  v6 = (_DWORD *)a2;
  if ( a3 != v5 )
  {
    v7 = a3 + 4;
    v8 = (_DWORD ***)(a2 + 24);
    do
    {
      *v6 = *(_DWORD *)(v7 - 4);
      *(v8 - 5) = *(_DWORD ***)v7;
      *(v8 - 4) = *(_DWORD ***)(v7 + 4);
      *(v8 - 3) = *(_DWORD ***)(v7 + 8);
      *(v8 - 2) = *(_DWORD ***)(v7 + 12);
      if ( v8 - 1 != (_DWORD ***)(v7 + 16) )
      {
        sub_620E5930(v8 - 1, &a3, **v8, *v8);
        *((_BYTE *)v8 - 3) = *(_BYTE *)(v7 + 17);
        sub_620E6A00(v7 + 16);
        v4 = v11;
        v5 = v12;
      }
      v7 += 36;
      v6 += 9;
      v8 += 9;
    }
    while ( v7 - 4 != v5 );
    result = a2;
  }
  v9 = (_DWORD *)v4[2];
  v10 = v6;
  if ( v6 == v9 )
  {
    v4[2] = v6;
  }
  else
  {
    do
    {
      sub_620E35D0(v10);
      v10 += 9;
    }
    while ( v10 != v9 );
    result = a2;
    v4[2] = v6;
  }
  return result;
}

/* ===== sub_620E5FB0 ===== */
/* 620E5FB0..620E5FC3  19 B */
int __thiscall sub_620E5FB0(_DWORD *this)
{
  int v1; // edx

  v1 = this[1];
  if ( v1 )
    return (this[2] - v1) >> 5;
  else
    return 0;
}

/* ===== sub_620E5FD0 ===== */
/* 620E5FD0..620E62D6  774 B */
unsigned int __thiscall sub_620E5FD0(_DWORD *this, char *a2, unsigned int a3, _DWORD *a4)
{
  unsigned int v4; // ebx
  char *v5; // esi
  unsigned int result; // eax
  int v7; // ecx
  unsigned int v8; // eax
  int v9; // esi
  int v10; // eax
  int v11; // edi
  char *i; // esi
  int j; // esi
  char *v14; // esi
  unsigned int v15; // eax
  char *v16; // edi
  _DWORD *v17; // edi
  _DWORD *k; // esi
  int v19; // ecx
  int v20; // eax
  char *v22; // ebp
  int v23; // esi
  unsigned int v24; // ebx
  char *v25; // ebx
  char *v26; // esi
  char *v27; // ebx
  int v28; // ebp
  _DWORD *v29; // ebx
  char *v30; // esi
  int v31; // ebp
  char *v32; // ebx
  char *v33; // esi
  _DWORD *v34; // [esp+10h] [ebp-Ch]
  int v35; // [esp+14h] [ebp-8h]
  int v36; // [esp+18h] [ebp-4h]
  unsigned int v37; // [esp+20h] [ebp+4h]
  int v38; // [esp+20h] [ebp+4h]
  int v39; // [esp+20h] [ebp+4h]
  char *v40; // [esp+24h] [ebp+8h]
  int v41; // [esp+24h] [ebp+8h]

  v4 = a3;
  v5 = (char *)this[2];
  result = (this[3] - (int)v5) >> 5;
  v34 = this;
  if ( result >= a3 )
  {
    if ( (v5 - a2) >> 5 >= a3 )
    {
      if ( !a3 )
        return result;
      result = 32 * a3;
      v27 = &v5[-32 * a3];
      v28 = this[2];
      v39 = 32 * a3;
      if ( v27 != v5 )
      {
        do
        {
          sub_620E7660(v28, v27);
          v27 += 32;
          v28 += 32;
        }
        while ( v27 != v5 );
        this = v34;
        result = 32 * a3;
      }
      v29 = (_DWORD *)this[2];
      v30 = (char *)v29 - result;
      if ( a2 != (char *)v29 - result )
      {
        v31 = (int)(v30 + 16);
        v41 = (int)(v29 + 4);
        do
        {
          v30 -= 32;
          v29 -= 8;
          v41 -= 32;
          v31 -= 32;
          *v29 = *(_DWORD *)v30;
          v29[1] = *((_DWORD *)v30 + 1);
          v29[2] = *((_DWORD *)v30 + 2);
          v29[3] = *((_DWORD *)v30 + 3);
          sub_620E5D60(v41, v31);
        }
        while ( v30 != a2 );
        this = v34;
        result = v39;
      }
      v32 = &a2[result];
      v33 = a2;
      if ( a2 != &a2[result] )
      {
        do
        {
          *(_DWORD *)v33 = *a4;
          *((_DWORD *)v33 + 1) = a4[1];
          *((_DWORD *)v33 + 2) = a4[2];
          *((_DWORD *)v33 + 3) = a4[3];
          sub_620E5D60((int)(v33 + 16), (int)(a4 + 4));
          v33 += 32;
        }
        while ( v33 != v32 );
        this = v34;
        result = v39;
      }
    }
    else
    {
      v22 = a2;
      result = 32 * a3;
      v38 = 32 * a3;
      if ( a2 != v5 )
      {
        v40 = &a2[32 * a3];
        do
        {
          sub_620E7660(v40, v22);
          v22 += 32;
          v40 += 32;
        }
        while ( v22 != v5 );
        result = v38;
        this = v34;
      }
      v23 = this[2];
      v24 = v4 - ((v23 - (int)a2) >> 5);
      if ( v24 )
      {
        do
        {
          sub_620E7660(v23, a4);
          v23 += 32;
          --v24;
        }
        while ( v24 );
        result = v38;
        this = v34;
      }
      v25 = (char *)this[2];
      v26 = a2;
      if ( a2 != v25 )
      {
        do
        {
          *(_DWORD *)v26 = *a4;
          *((_DWORD *)v26 + 1) = a4[1];
          *((_DWORD *)v26 + 2) = a4[2];
          *((_DWORD *)v26 + 3) = a4[3];
          sub_620E5D60((int)(v26 + 16), (int)(a4 + 4));
          v26 += 32;
        }
        while ( v26 != v25 );
        result = v38;
        v34[2] += v38;
        return result;
      }
    }
    this[2] += result;
    return result;
  }
  v7 = this[1];
  if ( !v7 || (v8 = (int)&v5[-v7] >> 5, a3 >= v8) )
    v8 = a3;
  if ( v7 )
    v9 = (int)&v5[-v7] >> 5;
  else
    v9 = 0;
  v10 = v9 + v8;
  v35 = v10;
  if ( v10 < 0 )
    v10 = 0;
  v36 = sub_620E8C20(32 * v10);
  v11 = v36;
  for ( i = (char *)v34[1]; i != a2; v11 += 32 )
  {
    sub_620E7660(v11, i);
    i += 32;
  }
  for ( j = v11; a3; --a3 )
  {
    sub_620E7660(j, a4);
    j += 32;
  }
  v14 = a2;
  v15 = 32 * v4 + v11;
  v16 = (char *)v34[2];
  if ( a2 != v16 )
  {
    v37 = v15;
    do
    {
      sub_620E7660(v37, v14);
      v14 += 32;
      v37 += 32;
    }
    while ( v14 != v16 );
  }
  v17 = (_DWORD *)v34[2];
  for ( k = (_DWORD *)v34[1]; k != v17; k += 8 )
    sub_620E34E0(k);
  sub_620E8C50((LPVOID)v34[1]);
  v19 = v34[1];
  v34[3] = v36 + 32 * v35;
  if ( v19 )
  {
    v20 = v34[2] - v19;
    v34[1] = v36;
    result = v36 + 32 * (v4 + (v20 >> 5));
  }
  else
  {
    v34[1] = v36;
    result = v36 + 32 * v4;
  }
  v34[2] = result;
  return result;
}

/* ===== sub_620E62E0 ===== */
/* 620E62E0..620E63A7  199 B */
_DWORD *__thiscall sub_620E62E0(_DWORD *this, _DWORD *a2, _DWORD *a3)
{
  _DWORD *v4; // ecx
  _DWORD *v5; // edx
  _DWORD *v6; // ebp
  _DWORD *v7; // ebx
  _DWORD *v8; // esi
  int v9; // edi
  _DWORD *v10; // edi
  _DWORD *v11; // esi
  _DWORD *result; // eax
  _DWORD *v13; // [esp+10h] [ebp-Ch]
  _DWORD *v14; // [esp+14h] [ebp-8h]
  int v15; // [esp+18h] [ebp-4h] BYREF
  int v16; // [esp+24h] [ebp+8h]

  v4 = a2;
  v5 = (_DWORD *)this[2];
  v6 = a3;
  v13 = this;
  v14 = v5;
  v7 = a2;
  if ( a3 != v5 )
  {
    v8 = a2 + 4;
    v16 = (char *)a3 - (char *)a2;
    do
    {
      *v7 = *v6;
      v7[1] = v6[1];
      v7[2] = v6[2];
      v7[3] = v6[3];
      v9 = (int)v8 + v16;
      if ( v8 != (_DWORD *)((char *)v8 + v16) )
      {
        sub_620E5930(v8, &v15, *(_DWORD **)v8[1], (_DWORD *)v8[1]);
        *((_BYTE *)v8 + 1) = *(_BYTE *)(v9 + 1);
        sub_620E6A00(v9);
        v5 = v14;
      }
      v6 += 8;
      v7 += 8;
      v8 += 8;
    }
    while ( v6 != v5 );
    v4 = a2;
    this = v13;
  }
  v10 = (_DWORD *)this[2];
  v11 = v7;
  if ( v7 == v10 )
  {
    this[2] = v7;
    return v4;
  }
  else
  {
    do
    {
      sub_620E34E0(v11);
      v11 += 8;
    }
    while ( v11 != v10 );
    result = a2;
    v13[2] = v7;
  }
  return result;
}

/* ===== sub_620E63B0 ===== */
/* 620E63B0..620E63D1  33 B */
void __stdcall sub_620E63B0(_DWORD *a1, _DWORD *a2)
{
  _DWORD *i; // esi

  for ( i = a1; i != a2; i += 8 )
    sub_620E34E0(i);
}

/* ===== sub_620E63E0 ===== */
/* 620E63E0..620E6418  56 B */
int __stdcall sub_620E63E0(int a1, int a2, int a3)
{
  int v3; // esi
  int v4; // edi

  v3 = a1;
  if ( a1 == a2 )
    return a3;
  v4 = a3;
  do
  {
    sub_620E7660(v4, v3);
    v3 += 32;
    v4 += 32;
  }
  while ( v3 != a2 );
  return v4;
}

/* ===== sub_620E6420 ===== */
/* 620E6420..620E65BC  412 B */
int __thiscall sub_620E6420(int this, _DWORD *a2, _DWORD *a3)
{
  _DWORD *v4; // edi
  int v5; // eax
  int v6; // edx
  int v7; // ebp
  unsigned int v8; // ecx
  int v9; // eax
  int v10; // eax
  int v11; // eax
  _DWORD *v12; // ebx
  int k; // ebp
  int v14; // eax
  _DWORD *v16; // ecx
  _DWORD *j; // eax
  _DWORD *v18; // ecx
  _DWORD *i; // eax
  int v20; // edx
  int v21; // [esp+10h] [ebp-8h]
  int v22; // [esp+14h] [ebp-4h]
  int v23; // [esp+1Ch] [ebp+4h]

  v4 = a2;
  v5 = *(_DWORD *)(this + 8);
  v6 = *(_DWORD *)(this + 4);
  v7 = ((int)a2 - v6) >> 2;
  v22 = v7;
  if ( (*(_DWORD *)(this + 12) - v5) >> 2 )
  {
    if ( (v5 - (int)a2) >> 2 )
    {
      sub_620E65D0(v5 - 4, v5, v5);
      v18 = *(_DWORD **)(this + 8);
      for ( i = v18 - 1; i != a2; *v18 = v20 )
      {
        v20 = *--i;
        --v18;
      }
      do
        *v4++ = *a3;
      while ( v4 != a2 + 1 );
    }
    else
    {
      sub_620E65D0(a2, v5, a2 + 1);
      sub_620E7240(*(_DWORD *)(this + 8), 1 - ((*(_DWORD *)(this + 8) - (int)a2) >> 2), a3);
      v16 = *(_DWORD **)(this + 8);
      for ( j = a2; j != v16; ++j )
        *j = *a3;
    }
    *(_DWORD *)(this + 8) += 4;
    return *(_DWORD *)(this + 4) + 4 * v7;
  }
  else
  {
    if ( !v6 || (v8 = (v5 - v6) >> 2, v8 <= 1) )
      v8 = 1;
    if ( v6 )
      v9 = (v5 - v6) >> 2;
    else
      v9 = 0;
    v10 = v8 + v9;
    v21 = v10;
    if ( v10 < 0 )
      v10 = 0;
    v11 = sub_620E8C20(4 * v10);
    v12 = *(_DWORD **)(this + 4);
    v23 = v11;
    for ( k = v11; v12 != v4; k += 4 )
      sub_620E7840(k, v12++);
    sub_620E7840(k, a3);
    sub_620E65D0(v4, *(_DWORD *)(this + 8), k + 4);
    nullsub_1(*(_DWORD *)(this + 4), *(_DWORD *)(this + 8));
    sub_620E8C50(*(LPVOID *)(this + 4));
    *(_DWORD *)(this + 12) = v23 + 4 * v21;
    v14 = sub_620E5650((_DWORD *)this);
    *(_DWORD *)(this + 4) = v23;
    *(_DWORD *)(this + 8) = v23 + 4 * v14 + 4;
    return v23 + 4 * v22;
  }
}

/* ===== nullsub_1 ===== */
/* 620E65C0..620E65C3  3 B */
void __stdcall nullsub_1(int a1, int a2)
{
  ;
}

/* ===== sub_620E65D0 ===== */
/* 620E65D0..620E65FE  46 B */
_DWORD *__stdcall sub_620E65D0(_DWORD *a1, _DWORD *a2, _DWORD *a3)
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
      *result = *v3;
    ++v3;
    ++result;
  }
  while ( v3 != a2 );
  return result;
}

/* ===== sub_620E6600 ===== */
/* 620E6600..620E69FD  1021 B */
_DWORD *__thiscall sub_620E6600(_DWORD *this, _DWORD *a2, _DWORD *a3)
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
  sub_620E7270(&a3);
  v4 = (_DWORD *)*v3;
  v5 = v3 + 2;
  v51 = v3;
  v6 = v3 + 2;
  if ( *v3 == dword_620FEEB0 )
  {
    v4 = (_DWORD *)*v5;
  }
  else
  {
    v7 = (_DWORD *)*v5;
    if ( *v5 != dword_620FEEB0 )
    {
      for ( i = (_DWORD *)*v7; i != (_DWORD *)dword_620FEEB0; i = (_DWORD *)*i )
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
      if ( *v5 == dword_620FEEB0 )
      {
        *v17 = v3[1];
      }
      else
      {
        v18 = v4;
        if ( *v4 != dword_620FEEB0 )
        {
          v19 = (_DWORD *)*v4;
          do
          {
            v18 = v19;
            v19 = (_DWORD *)*v19;
          }
          while ( v19 != (_DWORD *)dword_620FEEB0 );
          v17 = v52;
        }
        *v17 = v18;
        v14 = this;
      }
    }
    v20 = v14[1];
    if ( *(_DWORD **)(v20 + 8) == v3 )
    {
      if ( *v3 == dword_620FEEB0 )
      {
        j = (_DWORD *)v3[1];
      }
      else
      {
        v22 = (_DWORD *)v4[2];
        for ( j = v4; v22 != (_DWORD *)dword_620FEEB0; v22 = (_DWORD *)v22[2] )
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
          if ( *v26 != dword_620FEEB0 )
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
            if ( v35 != dword_620FEEB0 )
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
          if ( *v39 != dword_620FEEB0 )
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
          if ( v31 != dword_620FEEB0 )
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
            if ( *v42 != dword_620FEEB0 )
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
          if ( v45 != dword_620FEEB0 )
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
  sub_620E8C50(v51);
  v48 = a3;
  --v10[3];
  result = a2;
  *a2 = v48;
  return result;
}

/* ===== sub_620E6A00 ===== */
/* 620E6A00..620E6AEB  235 B */
_DWORD *__thiscall sub_620E6A00(_DWORD *this, int a2)
{
  int v3; // eax
  int *v4; // ebx
  int *v5; // edi
  int *v6; // esi
  _DWORD *v7; // edx
  _DWORD *result; // eax
  _DWORD *j; // ecx
  int v10; // ebp
  _DWORD *v11; // ecx
  int *i; // [esp+10h] [ebp-8h]
  int v13; // [esp+14h] [ebp-4h]

  v3 = dword_620FEEB0;
  v4 = (int *)this[1];
  v5 = *(int **)(*(_DWORD *)(a2 + 4) + 4);
  for ( i = v5; v5 != (int *)dword_620FEEB0; v4 = v6 )
  {
    v13 = v5[4];
    v6 = (int *)sub_620E8C20(0x14u);
    v6[4] = v13;
    v6[1] = (int)v4;
    if ( i == v5 )
      i = v6;
    v6[2] = sub_620E70B0(v5[2], v6);
    sub_620E72C0(v6 + 3, v5 + 3);
    *v4 = (int)v6;
    v5 = (int *)*v5;
    v3 = dword_620FEEB0;
  }
  *v4 = v3;
  *(_DWORD *)(this[1] + 4) = i;
  v7 = (_DWORD *)this[1];
  this[3] = *(_DWORD *)(a2 + 12);
  result = (_DWORD *)v7[1];
  if ( result == (_DWORD *)dword_620FEEB0 )
  {
    *v7 = v7;
    *(_DWORD *)(this[1] + 8) = this[1];
  }
  else
  {
    for ( j = (_DWORD *)*result; j != (_DWORD *)dword_620FEEB0; j = (_DWORD *)*j )
      result = j;
    *v7 = result;
    v10 = this[1];
    v11 = *(_DWORD **)(v10 + 4);
    for ( result = (_DWORD *)v11[2]; result != (_DWORD *)dword_620FEEB0; result = (_DWORD *)result[2] )
      v11 = result;
    *(_DWORD *)(v10 + 8) = v11;
  }
  return result;
}

/* ===== sub_620E6AF0 ===== */
/* 620E6AF0..620E6B2B  59 B */
int __stdcall sub_620E6AF0(void *a1)
{
  int result; // eax
  void *v2; // edi
  _DWORD *v3; // esi

  result = dword_620FEEB0;
  v2 = a1;
  v3 = a1;
  if ( a1 != (void *)dword_620FEEB0 )
  {
    do
    {
      sub_620E6AF0(v3[2]);
      v3 = (_DWORD *)*v3;
      sub_620E8C50(v2);
      result = dword_620FEEB0;
      v2 = v3;
    }
    while ( v3 != (_DWORD *)dword_620FEEB0 );
  }
  return result;
}

/* ===== sub_620E6B30 ===== */
/* 620E6B30..620E6BC1  145 B */
_DWORD *__thiscall sub_620E6B30(_DWORD *this)
{
  _DWORD *v2; // esi
  void *v3; // ebx
  int v4; // esi
  _DWORD *result; // eax
  _BYTE v6[4]; // [esp+10h] [ebp-4h] BYREF

  v2 = (_DWORD *)sub_620E8C20(0x14u);
  v2[1] = 0;
  v2[4] = 1;
  v3 = v2;
  std::_Lockit::_Lockit((std::_Lockit *)v6);
  if ( !dword_620FEEB0 )
  {
    dword_620FEEB0 = (int)v2;
    *v2 = 0;
    v3 = 0;
    *(_DWORD *)(dword_620FEEB0 + 8) = 0;
  }
  ++dword_620FEEB4;
  std::_Lockit::~_Lockit((std::_Lockit *)v6);
  if ( v3 )
    sub_620E8C50(v3);
  v4 = dword_620FEEB0;
  result = (_DWORD *)sub_620E8C20(0x14u);
  result[1] = v4;
  result[4] = 0;
  this[1] = result;
  this[3] = 0;
  *result = result;
  *(_DWORD *)(this[1] + 8) = this[1];
  return result;
}

/* ===== sub_620E6BD0 ===== */
/* 620E6BD0..620E6E35  613 B */
_DWORD *__thiscall sub_620E6BD0(_DWORD *this, _DWORD *a2, int a3, _DWORD *a4, _DWORD *a5)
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

  v6 = (_DWORD *)sub_620E8C20(0x14u);
  v6[1] = a4;
  v6[4] = 0;
  *v6 = dword_620FEEB0;
  v6[2] = dword_620FEEB0;
  sub_620E72C0(v6 + 3, a5);
  v7 = (_DWORD *)this[1];
  ++this[3];
  if ( a4 == v7 || a3 != dword_620FEEB0 || *a5 < a4[3] )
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
          if ( *v15 != dword_620FEEB0 )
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
        if ( v20 != dword_620FEEB0 )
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
          if ( v24 != dword_620FEEB0 )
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
        if ( *v19 != dword_620FEEB0 )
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

/* ===== sub_620E6E40 ===== */
/* 620E6E40..620E6E91  81 B */
_DWORD *__thiscall sub_620E6E40(void *this)
{
  _DWORD *v1; // eax
  _DWORD *result; // eax
  _DWORD *v3; // edx

  v1 = *(_DWORD **)this;
  if ( *(_DWORD *)(*(_DWORD *)this + 16) || *(_DWORD **)(v1[1] + 4) != v1 )
  {
    v3 = (_DWORD *)*v1;
    if ( *v1 == dword_620FEEB0 )
    {
      for ( result = (_DWORD *)v1[1]; *(_DWORD *)this == *result; result = (_DWORD *)result[1] )
        *(_DWORD *)this = result;
      *(_DWORD *)this = result;
    }
    else
    {
      for ( result = (_DWORD *)v3[2]; result != (_DWORD *)dword_620FEEB0; result = (_DWORD *)result[2] )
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

/* ===== sub_620E6EA0 ===== */
/* 620E6EA0..620E70A9  521 B */
_DWORD *__thiscall sub_620E6EA0(int this, _DWORD *a2, unsigned int a3, _DWORD *a4)
{
  int v5; // edi
  _DWORD *result; // eax
  int v7; // edx
  unsigned int v8; // ecx
  int v9; // eax
  int v10; // eax
  _DWORD *v11; // ecx
  _DWORD *n; // eax
  _DWORD *v13; // eax
  unsigned int v14; // edx
  _DWORD *v15; // edi
  _DWORD *v16; // edx
  _DWORD *v17; // eax
  int v18; // ecx
  int v19; // eax
  int v20; // ebx
  _DWORD *v21; // esi
  _DWORD *v22; // ecx
  _DWORD *v23; // eax
  unsigned int k; // ebp
  _DWORD *v25; // ecx
  _DWORD *m; // eax
  int v27; // ebp
  _DWORD *v28; // esi
  _DWORD *i; // ecx
  _DWORD *v30; // ecx
  _DWORD *j; // eax
  int v32; // esi
  int v34; // [esp+14h] [ebp-4h]
  int v35; // [esp+20h] [ebp+8h]

  v5 = this;
  result = *(_DWORD **)(this + 8);
  if ( (*(_DWORD *)(this + 12) - (int)result) >> 2 >= a3 )
  {
    if ( result - a2 >= a3 )
    {
      if ( a3 )
      {
        v27 = 4 * a3;
        v28 = *(_DWORD **)(this + 8);
        for ( i = &result[-a3]; i != result; ++v28 )
        {
          if ( v28 )
            *v28 = *i;
          ++i;
        }
        v30 = *(_DWORD **)(v5 + 8);
        for ( j = &v30[v27 / 0xFFFFFFFC]; j != a2; *v30 = v32 )
        {
          v32 = *--j;
          --v30;
        }
        for ( result = a2; result != &a2[v27 / 4u]; ++result )
          *result = *a4;
        *(_DWORD *)(v5 + 8) += v27;
      }
    }
    else
    {
      v20 = 4 * a3;
      v21 = &a2[a3];
      if ( a2 != result )
      {
        v22 = &v21[v20 / 0xFFFFFFFC];
        do
        {
          if ( v21 )
          {
            *v21 = *v22;
            v5 = this;
          }
          ++v22;
          ++v21;
        }
        while ( v22 != result );
      }
      v23 = *(_DWORD **)(v5 + 8);
      for ( k = a3 - (v23 - a2); k; --k )
      {
        if ( v23 )
          *v23 = *a4;
        ++v23;
      }
      v25 = *(_DWORD **)(v5 + 8);
      for ( m = a2; m != v25; ++m )
        *m = *a4;
      result = (_DWORD *)(v20 + *(_DWORD *)(v5 + 8));
      *(_DWORD *)(v5 + 8) = result;
    }
  }
  else
  {
    v7 = *(_DWORD *)(this + 4);
    if ( !v7 || (v8 = ((int)result - v7) >> 2, a3 >= v8) )
      v8 = a3;
    if ( v7 )
      v9 = ((int)result - v7) >> 2;
    else
      v9 = 0;
    v10 = v8 + v9;
    v34 = v10;
    if ( v10 < 0 )
      v10 = 0;
    v35 = sub_620E8C20(4 * v10);
    v11 = (_DWORD *)v35;
    for ( n = *(_DWORD **)(v5 + 4); n != a2; ++v11 )
    {
      if ( v11 )
        *v11 = *n;
      ++n;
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
          v5 = this;
        }
        ++v13;
        --v14;
      }
      while ( v14 );
    }
    v15 = *(_DWORD **)(v5 + 8);
    v16 = &v11[a3];
    if ( a2 != v15 )
    {
      v17 = a2;
      do
      {
        if ( v16 )
          *v16 = *v17;
        ++v17;
        ++v16;
      }
      while ( v17 != v15 );
    }
    sub_620E8C50(*(LPVOID *)(this + 4));
    *(_DWORD *)(this + 12) = v35 + 4 * v34;
    v18 = *(_DWORD *)(this + 4);
    if ( v18 )
    {
      v19 = *(_DWORD *)(this + 8);
      *(_DWORD *)(this + 4) = v35;
      result = (_DWORD *)(v35 + 4 * (a3 + ((v19 - v18) >> 2)));
    }
    else
    {
      *(_DWORD *)(this + 4) = v35;
      result = (_DWORD *)(v35 + 4 * a3);
    }
    *(_DWORD *)(this + 8) = result;
  }
  return result;
}

/* ===== sub_620E70B0 ===== */
/* 620E70B0..620E7137  135 B */
_DWORD *__stdcall sub_620E70B0(_DWORD *a1, _DWORD *a2)
{
  _DWORD *v2; // edi
  _DWORD *result; // eax
  _DWORD *v4; // ebx
  int v5; // ebp
  _DWORD *v6; // esi

  v2 = a1;
  result = a1;
  if ( a1 == (_DWORD *)dword_620FEEB0 )
  {
    *a2 = dword_620FEEB0;
  }
  else
  {
    v4 = a2;
    do
    {
      v5 = v2[4];
      v6 = (_DWORD *)sub_620E8C20(0x14u);
      v6[1] = v4;
      v6[4] = v5;
      if ( a1 == v2 )
        a1 = v6;
      v6[2] = sub_620E70B0(v2[2], v6);
      if ( v6 != (_DWORD *)-12 )
        v6[3] = v2[3];
      *v4 = v6;
      v2 = (_DWORD *)*v2;
      v4 = v6;
    }
    while ( v2 != (_DWORD *)dword_620FEEB0 );
    *v6 = dword_620FEEB0;
    return a1;
  }
  return result;
}

/* ===== sub_620E7140 ===== */
/* 620E7140..620E7192  82 B */
_DWORD *__thiscall sub_620E7140(_DWORD *this, int a2)
{
  _DWORD *result; // eax
  int v3; // ecx
  _DWORD *v4; // ecx

  result = *(_DWORD **)(a2 + 8);
  *(_DWORD *)(a2 + 8) = *result;
  if ( *result != dword_620FEEB0 )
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

/* ===== sub_620E71A0 ===== */
/* 620E71A0..620E71B9  25 B */
_DWORD *__cdecl sub_620E71A0(_DWORD **a1)
{
  _DWORD *result; // eax
  _DWORD *i; // ecx

  result = a1;
  for ( i = *a1; i != (_DWORD *)dword_620FEEB0; i = (_DWORD *)*i )
    result = i;
  return result;
}

/* ===== sub_620E71C0 ===== */
/* 620E71C0..620E7216  86 B */
int __thiscall sub_620E71C0(_DWORD *this, _DWORD *a2)
{
  int result; // eax
  int v3; // esi
  int v4; // ecx
  _DWORD *v5; // ecx

  result = *a2;
  *a2 = *(_DWORD *)(*a2 + 8);
  v3 = *(_DWORD *)(result + 8);
  if ( v3 != dword_620FEEB0 )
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

/* ===== sub_620E7220 ===== */
/* 620E7220..620E723B  27 B */
int __stdcall sub_620E7220(int a1, int a2)
{
  int result; // eax

  result = sub_620E8C20(0x14u);
  *(_DWORD *)(result + 4) = a1;
  *(_DWORD *)(result + 16) = a2;
  return result;
}

/* ===== sub_620E7240 ===== */
/* 620E7240..620E7265  37 B */
_DWORD *__stdcall sub_620E7240(_DWORD *a1, _DWORD *a2, _DWORD *a3)
{
  _DWORD *result; // eax
  _DWORD *v4; // ecx

  result = a2;
  if ( a2 )
  {
    v4 = a2;
    result = a1;
    do
    {
      if ( result )
        *result = *a3;
      ++result;
      v4 = (_DWORD *)((char *)v4 - 1);
    }
    while ( v4 );
  }
  return result;
}

/* ===== sub_620E7270 ===== */
/* 620E7270..620E72B3  67 B */
_DWORD *__thiscall sub_620E7270(void *this)
{
  _DWORD *v1; // edx
  _DWORD *result; // eax

  v1 = *(_DWORD **)(*(_DWORD *)this + 8);
  if ( v1 == (_DWORD *)dword_620FEEB0 )
  {
    for ( result = *(_DWORD **)(*(_DWORD *)this + 4); *(_DWORD *)this == result[2]; result = (_DWORD *)result[1] )
      *(_DWORD *)this = result;
    if ( *(_DWORD **)(*(_DWORD *)this + 8) != result )
      *(_DWORD *)this = result;
  }
  else
  {
    for ( result = (_DWORD *)*v1; result != (_DWORD *)dword_620FEEB0; result = (_DWORD *)*result )
      v1 = result;
    *(_DWORD *)this = v1;
  }
  return result;
}

/* ===== sub_620E72C0 ===== */
/* 620E72C0..620E72D1  17 B */
_DWORD *__cdecl sub_620E72C0(_DWORD *a1, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a1;
  if ( a1 )
    *a1 = *a2;
  return result;
}

/* ===== sub_620E72E0 ===== */
/* 620E72E0..620E74C0  480 B */
_DWORD *__cdecl sub_620E72E0(int a1, int a2)
{
  _DWORD *result; // eax
  _DWORD *v4; // edi
  int v5; // edi
  _DWORD *v6; // eax
  int v7; // eax
  int *v8; // edi
  int *v9; // ebx
  int *v10; // ecx
  _DWORD *v11; // edx
  _DWORD *j; // ecx
  int v13; // esi
  _DWORD *v14; // ecx
  int *i; // [esp+Ch] [ebp-18h]
  char v16[4]; // [esp+10h] [ebp-14h] BYREF
  int v17; // [esp+14h] [ebp-10h]
  int v18; // [esp+20h] [ebp-4h]
  void *v19; // [esp+2Ch] [ebp+8h]
  int *v20; // [esp+2Ch] [ebp+8h]

  result = (_DWORD *)a1;
  v17 = a1;
  v18 = 0;
  if ( a1 )
  {
    *(_DWORD *)a1 = *(_DWORD *)a2;
    *(_DWORD *)(a1 + 4) = *(_DWORD *)(a2 + 4);
    *(_DWORD *)(a1 + 8) = *(_DWORD *)(a2 + 8);
    *(_DWORD *)(a1 + 12) = *(_DWORD *)(a2 + 12);
    *(_DWORD *)(a1 + 16) = *(_DWORD *)(a2 + 16);
    *(_BYTE *)(a1 + 20) = *(_BYTE *)(a2 + 20);
    *(_BYTE *)(a1 + 21) = *(_BYTE *)(a2 + 21);
    *(_BYTE *)(a1 + 28) = *(_BYTE *)(a2 + 28);
    v4 = (_DWORD *)sub_620E8C20(0x14u);
    v19 = v4;
    v4[1] = 0;
    v4[4] = 1;
    std::_Lockit::_Lockit((std::_Lockit *)v16);
    if ( !dword_620FEEB0 )
    {
      dword_620FEEB0 = (int)v4;
      *v4 = 0;
      v19 = 0;
      *(_DWORD *)(dword_620FEEB0 + 8) = 0;
    }
    ++dword_620FEEB4;
    std::_Lockit::~_Lockit((std::_Lockit *)v16);
    if ( v19 )
      sub_620E8C50(v19);
    v5 = dword_620FEEB0;
    v6 = (_DWORD *)sub_620E8C20(0x14u);
    v6[1] = v5;
    v6[4] = 0;
    *(_DWORD *)(a1 + 24) = v6;
    *(_DWORD *)(a1 + 32) = 0;
    *v6 = v6;
    *(_DWORD *)(*(_DWORD *)(a1 + 24) + 8) = *(_DWORD *)(a1 + 24);
    v20 = *(int **)(a1 + 24);
    v7 = dword_620FEEB0;
    v8 = *(int **)(*(_DWORD *)(a2 + 24) + 4);
    for ( i = v8; v8 != (int *)dword_620FEEB0; v7 = dword_620FEEB0 )
    {
      v9 = (int *)sub_620E7220((int)v20, v8[4]);
      if ( i == v8 )
        i = v9;
      v9[2] = (int)sub_620E70B0((_DWORD *)v8[2], v9);
      sub_620E72C0(v9 + 3, v8 + 3);
      v10 = v20;
      v20 = v9;
      *v10 = (int)v9;
      v8 = (int *)*v8;
    }
    *v20 = v7;
    *(_DWORD *)(*(_DWORD *)(a1 + 24) + 4) = i;
    *(_DWORD *)(a1 + 32) = *(_DWORD *)(a2 + 32);
    v11 = *(_DWORD **)(a1 + 24);
    result = (_DWORD *)v11[1];
    if ( result == (_DWORD *)dword_620FEEB0 )
    {
      *v11 = v11;
      *(_DWORD *)(*(_DWORD *)(a1 + 24) + 8) = *(_DWORD *)(a1 + 24);
    }
    else
    {
      for ( j = (_DWORD *)*result; j != (_DWORD *)dword_620FEEB0; j = (_DWORD *)*j )
        result = j;
      *v11 = result;
      v13 = *(_DWORD *)(a1 + 24);
      v14 = *(_DWORD **)(v13 + 4);
      for ( result = (_DWORD *)v14[2]; result != (_DWORD *)dword_620FEEB0; result = (_DWORD *)result[2] )
        v14 = result;
      *(_DWORD *)(v13 + 8) = v14;
    }
  }
  return result;
}

/* ===== nullsub_2 ===== */
/* 620E74C0..620E74C1  1 B */
void nullsub_2()
{
  ;
}

/* ===== sub_620E74D0 ===== */
/* 620E74D0..620E7651  385 B */
int __usercall sub_620E74D0@<eax>(int result@<eax>, _DWORD *a2, _DWORD *a3)
{
  int v3; // edx
  _DWORD *v4; // ebp
  int v5; // eax
  int v6; // eax
  int v7; // eax
  _DWORD *v8; // ecx
  _DWORD *v9; // edi
  _DWORD *v10; // esi
  _DWORD *v11; // edi
  _DWORD *v12; // [esp+24h] [ebp+8h]

  v3 = 0;
  if ( a2 )
  {
    qmemcpy(a2, a3, 0x42Cu);
    v4 = a3 + 271;
    a2[267] = a3[267];
    a2[268] = a3[268];
    a2[269] = a3[269];
    a2[270] = a3[270];
    qmemcpy(a2 + 271, a3 + 271, 0xD9u);
    v5 = a3[326];
    if ( v5 )
      v3 = (a3[327] - v5) / 36;
    v6 = v3;
    if ( v3 < 0 )
      v6 = 0;
    v7 = sub_620E8C20(36 * v6);
    a2[326] = v7;
    v9 = (_DWORD *)a3[326];
    v10 = (_DWORD *)v7;
    v12 = (_DWORD *)a3[327];
    v8 = v12;
    if ( v9 != v12 )
    {
      v11 = v9 + 2;
      do
      {
        if ( v10 )
        {
          *v10 = *(v11 - 2);
          v10[1] = *(v11 - 1);
          v10[2] = *v11;
          v10[3] = v11[1];
          v10[4] = v11[2];
          sub_620E7A30(v11 + 3);
          v8 = v12;
        }
        v11 += 9;
        v10 += 9;
      }
      while ( v11 - 2 != v8 );
    }
    a2[327] = v10;
    a2[328] = v10;
    a2[329] = v4[58];
    a2[330] = v4[59];
    result = v4[60];
    a2[331] = result;
  }
  return result;
}

/* ===== sub_620E7660 ===== */
/* 620E7660..620E7831  465 B */
void __cdecl sub_620E7660(int a1, int a2)
{
  int v2; // ebx
  _DWORD *v3; // edi
  int v4; // edi
  _DWORD *v5; // eax
  int v6; // eax
  int *v7; // ebp
  int *v8; // edi
  int *v9; // ebx
  _DWORD *v10; // edx
  _DWORD **v11; // eax
  _DWORD *i; // ecx
  int v13; // esi
  int v14; // ecx
  int j; // eax
  void *v16; // [esp+Ch] [ebp-18h]
  int *v17; // [esp+Ch] [ebp-18h]
  _BYTE v18[4]; // [esp+10h] [ebp-14h] BYREF
  int v19; // [esp+14h] [ebp-10h]
  int v20; // [esp+20h] [ebp-4h]

  v19 = a1;
  v20 = 0;
  if ( a1 )
  {
    v2 = a2;
    *(_DWORD *)a1 = *(_DWORD *)a2;
    *(_DWORD *)(a1 + 4) = *(_DWORD *)(a2 + 4);
    *(_DWORD *)(a1 + 8) = *(_DWORD *)(a2 + 8);
    *(_DWORD *)(a1 + 12) = *(_DWORD *)(a2 + 12);
    *(_BYTE *)(a1 + 16) = *(_BYTE *)(a2 + 16);
    *(_BYTE *)(a1 + 17) = *(_BYTE *)(a2 + 17);
    *(_BYTE *)(a1 + 24) = *(_BYTE *)(a2 + 24);
    v3 = (_DWORD *)sub_620E8C20(0x14u);
    v16 = v3;
    v3[1] = 0;
    v3[4] = 1;
    std::_Lockit::_Lockit((std::_Lockit *)v18);
    if ( !dword_620FEEB0 )
    {
      dword_620FEEB0 = (int)v3;
      *v3 = 0;
      v16 = 0;
      *(_DWORD *)(dword_620FEEB0 + 8) = 0;
    }
    ++dword_620FEEB4;
    std::_Lockit::~_Lockit((std::_Lockit *)v18);
    if ( v16 )
      sub_620E8C50(v16);
    v4 = dword_620FEEB0;
    v5 = (_DWORD *)sub_620E8C20(0x14u);
    v5[1] = v4;
    v5[4] = 0;
    *(_DWORD *)(a1 + 20) = v5;
    *(_DWORD *)(a1 + 28) = 0;
    *v5 = v5;
    *(_DWORD *)(*(_DWORD *)(a1 + 20) + 8) = *(_DWORD *)(a1 + 20);
    v6 = dword_620FEEB0;
    v7 = *(int **)(a1 + 20);
    v8 = *(int **)(*(_DWORD *)(a2 + 20) + 4);
    v17 = v8;
    if ( v8 != (int *)dword_620FEEB0 )
    {
      do
      {
        v9 = (int *)sub_620E7220((int)v7, v8[4]);
        if ( v17 == v8 )
          v17 = v9;
        v9[2] = (int)sub_620E70B0((_DWORD *)v8[2], v9);
        sub_620E72C0(v9 + 3, v8 + 3);
        *v7 = (int)v9;
        v8 = (int *)*v8;
        v6 = dword_620FEEB0;
        v7 = v9;
      }
      while ( v8 != (int *)dword_620FEEB0 );
      v2 = a2;
    }
    *v7 = v6;
    *(_DWORD *)(*(_DWORD *)(a1 + 20) + 4) = v17;
    v10 = *(_DWORD **)(a1 + 20);
    *(_DWORD *)(a1 + 28) = *(_DWORD *)(v2 + 28);
    v11 = (_DWORD **)v10[1];
    if ( v11 == (_DWORD **)dword_620FEEB0 )
    {
      *v10 = v10;
      *(_DWORD *)(*(_DWORD *)(a1 + 20) + 8) = *(_DWORD *)(a1 + 20);
    }
    else
    {
      for ( i = *v11; i != (_DWORD *)dword_620FEEB0; i = (_DWORD *)*i )
        v11 = (_DWORD **)i;
      *v10 = v11;
      v13 = *(_DWORD *)(a1 + 20);
      v14 = *(_DWORD *)(v13 + 4);
      for ( j = *(_DWORD *)(v14 + 8); j != dword_620FEEB0; j = *(_DWORD *)(j + 8) )
        v14 = j;
      *(_DWORD *)(v13 + 8) = v14;
    }
  }
}

/* ===== sub_620E7840 ===== */
/* 620E7840..620E7851  17 B */
_DWORD *__cdecl sub_620E7840(_DWORD *a1, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a1;
  if ( a1 )
    *a1 = *a2;
  return result;
}

/* ===== sub_620E7860 ===== */
/* 620E7860..620E787D  29 B */
_DWORD *__cdecl sub_620E7860(_DWORD *a1, _DWORD *a2)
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

/* ===== sub_620E7880 ===== */
/* 620E7880..620E7A28  424 B */
_DWORD *__thiscall sub_620E7880(_DWORD *this, _DWORD *a2)
{
  _DWORD *v2; // eax
  _DWORD *v3; // esi
  _DWORD *v4; // ebx
  _DWORD *v5; // edi
  int v6; // edx
  _DWORD *v7; // eax
  void **v8; // ebp
  int v9; // eax
  void **v10; // edi
  _DWORD *v11; // eax
  _DWORD *v12; // ebp
  int *v13; // ebp
  _DWORD *v14; // edi
  int v15; // eax
  _DWORD *v16; // ebx
  _DWORD *v17; // edx
  _DWORD **v18; // eax
  _DWORD *i; // ecx
  int v20; // esi
  int v21; // ecx
  int j; // eax
  _DWORD *result; // eax
  _DWORD *v24; // [esp+Ch] [ebp-Ch]
  _DWORD *v25; // [esp+10h] [ebp-8h]
  int v26; // [esp+14h] [ebp-4h] BYREF

  v2 = a2;
  v3 = this + 5;
  v4 = a2 + 5;
  *this = *a2;
  this[1] = v2[1];
  this[2] = v2[2];
  this[3] = v2[3];
  v24 = this;
  this[4] = v2[4];
  v25 = v4;
  if ( this + 5 == v4 )
    return this;
  v5 = (_DWORD *)this[6];
  v6 = this[8];
  v7 = (_DWORD *)*v5;
  a2 = (_DWORD *)*v5;
  if ( v6 )
  {
    v9 = dword_620FEEB0;
    v10 = (void **)v5[1];
    v8 = v10;
    if ( v10 != (void **)dword_620FEEB0 )
    {
      do
      {
        sub_620E6AF0(v10[2]);
        v10 = (void **)*v10;
        sub_620E8C50(v8);
        v9 = dword_620FEEB0;
        v8 = v10;
      }
      while ( v10 != (void **)dword_620FEEB0 );
      this = v24;
    }
    *(_DWORD *)(v3[1] + 4) = v9;
    v11 = (_DWORD *)v3[1];
    v3[3] = 0;
    *v11 = v11;
    *(_DWORD *)(v3[1] + 8) = v3[1];
  }
  else if ( v7 != v5 )
  {
    do
    {
      v12 = v7;
      sub_620E7270(&a2);
      sub_620E6600(v3, &v26, v12);
      v7 = a2;
    }
    while ( a2 != v5 );
    this = v24;
  }
  v13 = (int *)v3[1];
  *((_BYTE *)v3 + 1) = *((_BYTE *)v4 + 1);
  v15 = dword_620FEEB0;
  a2 = *(_DWORD **)(v4[1] + 4);
  v14 = a2;
  if ( a2 != (_DWORD *)dword_620FEEB0 )
  {
    do
    {
      v16 = (_DWORD *)sub_620E7220((int)v13, v14[4]);
      if ( a2 == v14 )
        a2 = v16;
      v16[2] = sub_620E70B0((_DWORD *)v14[2], v16);
      sub_620E72C0(v16 + 3, v14 + 3);
      *v13 = (int)v16;
      v14 = (_DWORD *)*v14;
      v15 = dword_620FEEB0;
      v13 = v16;
    }
    while ( v14 != (_DWORD *)dword_620FEEB0 );
    v4 = v25;
    this = v24;
  }
  *v13 = v15;
  *(_DWORD *)(v3[1] + 4) = a2;
  v3[3] = v4[3];
  v17 = (_DWORD *)v3[1];
  v18 = (_DWORD **)v17[1];
  if ( v18 == (_DWORD **)dword_620FEEB0 )
  {
    *v17 = v17;
    *(_DWORD *)(v3[1] + 8) = v3[1];
    return this;
  }
  for ( i = *v18; i != (_DWORD *)dword_620FEEB0; i = (_DWORD *)*i )
    v18 = (_DWORD **)i;
  *v17 = v18;
  v20 = v3[1];
  v21 = *(_DWORD *)(v20 + 4);
  for ( j = *(_DWORD *)(v21 + 8); j != dword_620FEEB0; j = *(_DWORD *)(j + 8) )
    v21 = j;
  result = v24;
  *(_DWORD *)(v20 + 8) = v21;
  return result;
}

/* ===== sub_620E7A30 ===== */
/* 620E7A30..620E7B23  243 B */
int __thiscall sub_620E7A30(int this, int a2)
{
  int v2; // ebx
  int *v4; // ebp
  int *v5; // esi
  int v6; // eax
  int *v7; // ebx
  _DWORD *v8; // edx
  _DWORD **v9; // eax
  _DWORD *i; // ecx
  int v11; // edx
  int v12; // ecx
  int j; // eax
  int result; // eax
  int *v15; // [esp+10h] [ebp-4h]

  v2 = a2;
  *(_BYTE *)this = *(_BYTE *)a2;
  *(_BYTE *)(this + 1) = *(_BYTE *)(a2 + 1);
  *(_BYTE *)(this + 8) = *(_BYTE *)(a2 + 8);
  sub_620E6B30((_DWORD *)this);
  v4 = *(int **)(this + 4);
  v5 = *(int **)(*(_DWORD *)(a2 + 4) + 4);
  v6 = dword_620FEEB0;
  v15 = v5;
  if ( v5 != (int *)dword_620FEEB0 )
  {
    do
    {
      v7 = (int *)sub_620E7220((int)v4, v5[4]);
      if ( v15 == v5 )
        v15 = v7;
      v7[2] = (int)sub_620E70B0((_DWORD *)v5[2], v7);
      sub_620E72C0(v7 + 3, v5 + 3);
      *v4 = (int)v7;
      v5 = (int *)*v5;
      v6 = dword_620FEEB0;
      v4 = v7;
    }
    while ( v5 != (int *)dword_620FEEB0 );
    v2 = a2;
  }
  *v4 = v6;
  *(_DWORD *)(*(_DWORD *)(this + 4) + 4) = v15;
  v8 = *(_DWORD **)(this + 4);
  *(_DWORD *)(this + 12) = *(_DWORD *)(v2 + 12);
  v9 = (_DWORD **)v8[1];
  if ( v9 == (_DWORD **)dword_620FEEB0 )
  {
    *v8 = v8;
    *(_DWORD *)(*(_DWORD *)(this + 4) + 8) = *(_DWORD *)(this + 4);
    return this;
  }
  else
  {
    for ( i = *v9; i != (_DWORD *)dword_620FEEB0; i = (_DWORD *)*i )
      v9 = (_DWORD **)i;
    *v8 = v9;
    v11 = *(_DWORD *)(this + 4);
    v12 = *(_DWORD *)(v11 + 4);
    for ( j = *(_DWORD *)(v12 + 8); j != dword_620FEEB0; j = *(_DWORD *)(j + 8) )
      v12 = j;
    result = this;
    *(_DWORD *)(v11 + 8) = v12;
  }
  return result;
}

/* ===== sub_620E7B30 ===== */
/* 620E7B30..620E7E0D  733 B */
void __cdecl sub_620E7B30(char *a1, char *a2, char *a3)
{
  char *v3; // ebx
  int v4; // eax
  char *v5; // esi
  _DWORD *v6; // ebp
  char *v7; // edi
  char *v8; // esi
  char *v9; // ebp
  signed int v10; // eax
  char *v11; // ecx
  char *v12; // edi
  char *v13; // ebp
  char *i; // esi
  char *v15; // esi
  _DWORD v16[4]; // [esp-88h] [ebp-F0h] BYREF
  char v17; // [esp-78h] [ebp-E0h]
  int v18; // [esp-74h] [ebp-DCh]
  int v19; // [esp-70h] [ebp-D8h]
  int v20; // [esp-6Ch] [ebp-D4h]
  _DWORD v21[4]; // [esp-68h] [ebp-D0h] BYREF
  char v22; // [esp-58h] [ebp-C0h]
  int v23; // [esp-54h] [ebp-BCh]
  int v24; // [esp-50h] [ebp-B8h]
  int v25; // [esp-4Ch] [ebp-B4h]
  _DWORD v26[4]; // [esp-48h] [ebp-B0h] BYREF
  char v27; // [esp-38h] [ebp-A0h]
  char *v28; // [esp-28h] [ebp-90h]
  int v29; // [esp-24h] [ebp-8Ch] BYREF
  int v30; // [esp-20h] [ebp-88h]
  int v31; // [esp-1Ch] [ebp-84h]
  int v32; // [esp-18h] [ebp-80h]
  __int16 v33; // [esp-14h] [ebp-7Ch]
  int v34; // [esp-10h] [ebp-78h]
  int v35; // [esp-Ch] [ebp-74h]
  int v36; // [esp-8h] [ebp-70h]
  char *v37; // [esp-4h] [ebp-6Ch]
  _DWORD *v38; // [esp+10h] [ebp-58h]
  _DWORD *v39; // [esp+14h] [ebp-54h]
  int *v40; // [esp+18h] [ebp-50h]
  _DWORD v41[4]; // [esp+1Ch] [ebp-4Ch] BYREF
  char v42[16]; // [esp+2Ch] [ebp-3Ch] BYREF
  _BYTE v43[16]; // [esp+3Ch] [ebp-2Ch] BYREF
  char v44[16]; // [esp+4Ch] [ebp-1Ch] BYREF
  int v45; // [esp+64h] [ebp-4h]

  v3 = a1;
  v4 = a2 - a1;
  LOBYTE(v4) = ((_BYTE)a2 - (_BYTE)a1) & 0xE0;
  if ( v4 > 512 )
  {
    v7 = a2;
    v8 = a1;
    do
    {
      v37 = a3;
      v28 = a3;
      v38 = v26;
      sub_620E8200(v7 - 32);
      v39 = v21;
      v45 = 1;
      sub_620E8200(&v8[32 * (((v7 - v8) >> 5) / 2)]);
      LOBYTE(v45) = 2;
      v40 = v16;
      sub_620E8200(v8);
      v45 = -1;
      sub_620E8810(
        &v29,
        v16[0],
        v16[1],
        v16[2],
        v16[3],
        v17,
        v18,
        v19,
        v20,
        v21[0],
        v21[1],
        v21[2],
        v21[3],
        v22,
        v23,
        v24,
        v25,
        v26[0],
        v26[1],
        v26[2],
        v26[3],
        v27);
      v9 = (char *)sub_620E89B0(v8, v7, v29, v30, v31, v32, v33, v34, v35, v36);
      v10 = v7 - v9;
      LOBYTE(v10) = ((_BYTE)v7 - (_BYTE)v9) & 0xE0;
      v37 = 0;
      if ( v10 > (int)((v9 - v8) & 0xFFFFFFE0) )
      {
        sub_620E8530(v8, v9, a3);
        v8 = v9;
      }
      else
      {
        sub_620E8530(v9, v7, a3);
        v7 = v9;
      }
    }
    while ( (int)((v7 - v8) & 0xFFFFFFE0) > 512 );
    v11 = a2;
    v12 = a1 + 512;
    LOBYTE(a1) = (_BYTE)a3;
    v13 = v3 + 32;
    if ( v3 + 32 != v3 + 512 )
    {
      do
      {
        sub_620E8200(v13);
        v45 = 3;
        if ( (unsigned __int8)sub_620E7E10(v43, v3) )
        {
          for ( i = v13; i != v3; sub_620E8050(i) )
            i -= 32;
          sub_620E8050(v43);
        }
        else
        {
          v37 = a1;
          v40 = &v29;
          sub_620E8200(v43);
          sub_620E8650(v13, v29, v30, v31, v32, v33, v34, v35, v36);
        }
        v45 = -1;
        sub_620E5490((int)v44);
        v13 += 32;
      }
      while ( v13 != v12 );
      v11 = a2;
    }
    v15 = v3 + 512;
    if ( v12 != v11 )
    {
      do
      {
        v37 = a3;
        v40 = &v29;
        sub_620E8200(v15);
        sub_620E8650(v15, v29, v30, v31, v32, v33, v34, v35, v36);
        v15 += 32;
      }
      while ( v15 != a2 );
    }
  }
  else if ( a1 != a2 )
  {
    v5 = a1 + 32;
    if ( a1 + 32 != a2 )
    {
      v6 = a1 + 64;
      do
      {
        v41[0] = *(_DWORD *)v5;
        v41[1] = *((_DWORD *)v5 + 1);
        v41[2] = *((_DWORD *)v5 + 2);
        v41[3] = *((_DWORD *)v5 + 3);
        sub_620E83B0(v6 - 4);
        v45 = 0;
        if ( (unsigned __int8)sub_620E7E10(v41, a1) )
        {
          sub_620E7E60(a1, v5, v6);
          sub_620E8050(v41);
        }
        else
        {
          v37 = a3;
          sub_620E8200(v41);
          sub_620E8650(v5, v29, v30, v31, v32, v33, v34, v35, v36);
        }
        v45 = -1;
        sub_620E5490((int)v42);
        v5 += 32;
        v6 += 8;
      }
      while ( v5 != a2 );
    }
  }
}

/* ===== sub_620E7E10 ===== */
/* 620E7E10..620E7E5E  78 B */
bool __stdcall sub_620E7E10(_DWORD *a1, _DWORD *a2)
{
  int v2; // eax
  int v3; // ecx
  unsigned int v5; // eax
  unsigned int v6; // ecx

  v2 = a1[3];
  v3 = a2[3];
  if ( v2 > v3 )
    return 0;
  if ( v2 < v3 )
    return 1;
  if ( *a1 < *a2 )
    return 0;
  if ( *a1 > *a2 )
    return 1;
  v5 = a1[1];
  v6 = a2[1];
  return v5 >= v6 && v5 > v6;
}

/* ===== sub_620E7E60 ===== */
/* 620E7E60..620E8027  455 B */
_DWORD *__cdecl sub_620E7E60(_DWORD *a1, _DWORD *a2, _DWORD *a3)
{
  _DWORD *v3; // eax
  _DWORD *v4; // ebx
  _DWORD *v5; // ecx
  int v6; // edi
  _DWORD *v7; // esi
  _DWORD *v8; // edi
  int v9; // edx
  _DWORD *v10; // eax
  void **i; // ebp
  int v12; // eax
  void **v13; // edi
  _DWORD *v14; // eax
  _DWORD *v15; // ebp
  int *v16; // ebp
  int v17; // eax
  _DWORD *v18; // edi
  _DWORD *v19; // ebx
  _DWORD *v20; // ecx
  _DWORD *v21; // edx
  _DWORD **v22; // ecx
  _DWORD *j; // eax
  int v24; // esi
  _DWORD *v26; // [esp+0h] [ebp-10h] BYREF
  _DWORD *v27; // [esp+4h] [ebp-Ch]
  _DWORD *v28; // [esp+8h] [ebp-8h]
  int v29; // [esp+Ch] [ebp-4h] BYREF
  _DWORD *v30; // [esp+18h] [ebp+8h]

  v3 = a2;
  if ( a1 == a2 )
    return a3;
  v4 = a2 + 4;
  v5 = a3 + 5;
  do
  {
    v3 -= 8;
    a3 -= 8;
    v5 -= 8;
    v4 -= 8;
    *a3 = *v3;
    v30 = v3;
    v6 = v3[1];
    v28 = v4;
    a3[1] = v6;
    v27 = v5;
    a3[2] = v3[2];
    a3[3] = v3[3];
    v7 = v5 - 1;
    if ( v5 - 1 != v4 )
    {
      v8 = (_DWORD *)*v5;
      v9 = v5[2];
      v10 = *(_DWORD **)*v5;
      v26 = v10;
      if ( v9 )
      {
        v12 = dword_620FEEB0;
        v13 = (void **)v8[1];
        for ( i = v13; v13 != (void **)dword_620FEEB0; i = v13 )
        {
          sub_620E6AF0(v13[2]);
          v13 = (void **)*v13;
          sub_620E8C50(i);
          v12 = dword_620FEEB0;
        }
        *(_DWORD *)(v7[1] + 4) = v12;
        v14 = (_DWORD *)v7[1];
        v7[3] = 0;
        *v14 = v14;
        *(_DWORD *)(v7[1] + 8) = v7[1];
      }
      else if ( v10 != v8 )
      {
        do
        {
          v15 = v10;
          sub_620E7270(&v26);
          sub_620E6600(v7, &v29, v15);
          v10 = v26;
        }
        while ( v26 != v8 );
      }
      v16 = (int *)v7[1];
      *((_BYTE *)v7 + 1) = *((_BYTE *)v4 + 1);
      v17 = dword_620FEEB0;
      v26 = *(_DWORD **)(v4[1] + 4);
      v18 = v26;
      if ( v26 != (_DWORD *)dword_620FEEB0 )
      {
        do
        {
          v19 = (_DWORD *)sub_620E7220((int)v16, v18[4]);
          if ( v26 == v18 )
            v26 = v19;
          v19[2] = sub_620E70B0((_DWORD *)v18[2], v19);
          sub_620E72C0(v19 + 3, v18 + 3);
          *v16 = (int)v19;
          v18 = (_DWORD *)*v18;
          v17 = dword_620FEEB0;
          v16 = v19;
        }
        while ( v18 != (_DWORD *)dword_620FEEB0 );
        v4 = v28;
      }
      v20 = v26;
      *v16 = v17;
      *(_DWORD *)(v7[1] + 4) = v20;
      v7[3] = v4[3];
      v21 = (_DWORD *)v7[1];
      v22 = (_DWORD **)v21[1];
      if ( v22 == (_DWORD **)dword_620FEEB0 )
      {
        *v21 = v21;
        *(_DWORD *)(v7[1] + 8) = v7[1];
      }
      else
      {
        for ( j = *v22; j != (_DWORD *)dword_620FEEB0; j = (_DWORD *)*j )
          v22 = (_DWORD **)j;
        *v21 = v22;
        v24 = v7[1];
        *(_DWORD *)(v24 + 8) = sub_620E8030(*(_DWORD *)(v24 + 4));
      }
      v5 = v27;
      v3 = v30;
    }
  }
  while ( v3 != a1 );
  return a3;
}

/* ===== sub_620E8030 ===== */
/* 620E8030..620E804B  27 B */
int __cdecl sub_620E8030(int a1)
{
  int result; // eax
  int i; // ecx

  result = a1;
  for ( i = *(_DWORD *)(a1 + 8); i != dword_620FEEB0; i = *(_DWORD *)(i + 8) )
    result = i;
  return result;
}

/* ===== sub_620E8050 ===== */
/* 620E8050..620E81F6  422 B */
_DWORD *__thiscall sub_620E8050(_DWORD *this, _DWORD *a2)
{
  _DWORD *v2; // eax
  _DWORD *v3; // ebx
  _DWORD *v4; // esi
  _DWORD *v5; // edi
  int v6; // edx
  _DWORD *v7; // eax
  void **v8; // ebp
  int v9; // eax
  void **v10; // edi
  _DWORD *v11; // eax
  _DWORD *v12; // ebp
  int *v13; // ebp
  _DWORD *v14; // edi
  int v15; // eax
  _DWORD *v16; // ebx
  _DWORD *v17; // edx
  _DWORD **v18; // eax
  _DWORD *i; // ecx
  int v20; // esi
  int v21; // ecx
  int j; // eax
  _DWORD *result; // eax
  _DWORD *v24; // [esp+Ch] [ebp-Ch]
  _DWORD *v25; // [esp+10h] [ebp-8h]
  int v26; // [esp+14h] [ebp-4h] BYREF

  v2 = a2;
  v3 = a2 + 4;
  *this = *a2;
  v24 = this;
  v25 = v3;
  this[1] = v2[1];
  this[2] = v2[2];
  v4 = this + 4;
  this[3] = v2[3];
  if ( this + 4 == v3 )
    return this;
  v5 = (_DWORD *)this[5];
  v6 = this[7];
  v7 = (_DWORD *)*v5;
  a2 = (_DWORD *)*v5;
  if ( v6 )
  {
    v9 = dword_620FEEB0;
    v10 = (void **)v5[1];
    v8 = v10;
    if ( v10 != (void **)dword_620FEEB0 )
    {
      do
      {
        sub_620E6AF0(v10[2]);
        v10 = (void **)*v10;
        sub_620E8C50(v8);
        v9 = dword_620FEEB0;
        v8 = v10;
      }
      while ( v10 != (void **)dword_620FEEB0 );
      this = v24;
    }
    *(_DWORD *)(v4[1] + 4) = v9;
    v11 = (_DWORD *)v4[1];
    v4[3] = 0;
    *v11 = v11;
    *(_DWORD *)(v4[1] + 8) = v4[1];
  }
  else if ( v7 != v5 )
  {
    do
    {
      v12 = v7;
      sub_620E7270(&a2);
      sub_620E6600(v4, &v26, v12);
      v7 = a2;
    }
    while ( a2 != v5 );
    this = v24;
  }
  v13 = (int *)v4[1];
  *((_BYTE *)v4 + 1) = *((_BYTE *)v3 + 1);
  v15 = dword_620FEEB0;
  a2 = *(_DWORD **)(v3[1] + 4);
  v14 = a2;
  if ( a2 != (_DWORD *)dword_620FEEB0 )
  {
    do
    {
      v16 = (_DWORD *)sub_620E7220((int)v13, v14[4]);
      if ( a2 == v14 )
        a2 = v16;
      v16[2] = sub_620E70B0((_DWORD *)v14[2], v16);
      sub_620E72C0(v16 + 3, v14 + 3);
      *v13 = (int)v16;
      v14 = (_DWORD *)*v14;
      v15 = dword_620FEEB0;
      v13 = v16;
    }
    while ( v14 != (_DWORD *)dword_620FEEB0 );
    v3 = v25;
    this = v24;
  }
  *v13 = v15;
  *(_DWORD *)(v4[1] + 4) = a2;
  v4[3] = v3[3];
  v17 = (_DWORD *)v4[1];
  v18 = (_DWORD **)v17[1];
  if ( v18 == (_DWORD **)dword_620FEEB0 )
  {
    *v17 = v17;
    *(_DWORD *)(v4[1] + 8) = v4[1];
    return this;
  }
  for ( i = *v18; i != (_DWORD *)dword_620FEEB0; i = (_DWORD *)*i )
    v18 = (_DWORD **)i;
  *v17 = v18;
  v20 = v4[1];
  v21 = *(_DWORD *)(v20 + 4);
  for ( j = *(_DWORD *)(v21 + 8); j != dword_620FEEB0; j = *(_DWORD *)(j + 8) )
    v21 = j;
  result = v24;
  *(_DWORD *)(v20 + 8) = v21;
  return result;
}

/* ===== sub_620E8200 ===== */
/* 620E8200..620E83A3  419 B */
_DWORD *__thiscall sub_620E8200(_DWORD *this, int a2)
{
  int v2; // ebx
  char *v3; // esi
  _DWORD *v4; // edi
  int v5; // edi
  _DWORD *v6; // eax
  int v7; // eax
  int *v8; // ebp
  int *v9; // edi
  int *v10; // ebx
  _DWORD *v11; // edx
  _DWORD **v12; // eax
  _DWORD *i; // ecx
  int v14; // esi
  int v15; // ecx
  int j; // eax
  _DWORD *result; // eax
  void *v18; // [esp+10h] [ebp-Ch]
  int *v19; // [esp+10h] [ebp-Ch]
  _BYTE v21[4]; // [esp+18h] [ebp-4h] BYREF

  v2 = a2;
  *this = *(_DWORD *)a2;
  this[1] = *(_DWORD *)(a2 + 4);
  this[2] = *(_DWORD *)(a2 + 8);
  v3 = (char *)(this + 4);
  this[3] = *(_DWORD *)(a2 + 12);
  *((_BYTE *)this + 16) = *(_BYTE *)(a2 + 16);
  *((_BYTE *)this + 17) = *(_BYTE *)(a2 + 17);
  *((_BYTE *)this + 24) = *(_BYTE *)(a2 + 24);
  v4 = (_DWORD *)sub_620E8C20(0x14u);
  v4[1] = 0;
  v4[4] = 1;
  v18 = v4;
  std::_Lockit::_Lockit((std::_Lockit *)v21);
  if ( !dword_620FEEB0 )
  {
    dword_620FEEB0 = (int)v4;
    *v4 = 0;
    v18 = 0;
    *(_DWORD *)(dword_620FEEB0 + 8) = 0;
  }
  ++dword_620FEEB4;
  std::_Lockit::~_Lockit((std::_Lockit *)v21);
  if ( v18 )
    sub_620E8C50(v18);
  v5 = dword_620FEEB0;
  v6 = (_DWORD *)sub_620E8C20(0x14u);
  v6[1] = v5;
  v6[4] = 0;
  *((_DWORD *)v3 + 1) = v6;
  *((_DWORD *)v3 + 3) = 0;
  *v6 = v6;
  *(_DWORD *)(*((_DWORD *)v3 + 1) + 8) = *((_DWORD *)v3 + 1);
  v7 = dword_620FEEB0;
  v8 = (int *)*((_DWORD *)v3 + 1);
  v9 = *(int **)(*(_DWORD *)(a2 + 20) + 4);
  v19 = v9;
  if ( v9 != (int *)dword_620FEEB0 )
  {
    do
    {
      v10 = (int *)sub_620E7220((int)v8, v9[4]);
      if ( v19 == v9 )
        v19 = v10;
      v10[2] = (int)sub_620E70B0((_DWORD *)v9[2], v10);
      sub_620E72C0(v10 + 3, v9 + 3);
      *v8 = (int)v10;
      v9 = (int *)*v9;
      v7 = dword_620FEEB0;
      v8 = v10;
    }
    while ( v9 != (int *)dword_620FEEB0 );
    v2 = a2;
  }
  *v8 = v7;
  *(_DWORD *)(*((_DWORD *)v3 + 1) + 4) = v19;
  v11 = (_DWORD *)*((_DWORD *)v3 + 1);
  *((_DWORD *)v3 + 3) = *(_DWORD *)(v2 + 28);
  v12 = (_DWORD **)v11[1];
  if ( v12 == (_DWORD **)dword_620FEEB0 )
  {
    result = this;
    *v11 = v11;
    *(_DWORD *)(*((_DWORD *)v3 + 1) + 8) = *((_DWORD *)v3 + 1);
  }
  else
  {
    for ( i = *v12; i != (_DWORD *)dword_620FEEB0; i = (_DWORD *)*i )
      v12 = (_DWORD **)i;
    *v11 = v12;
    v14 = *((_DWORD *)v3 + 1);
    v15 = *(_DWORD *)(v14 + 4);
    for ( j = *(_DWORD *)(v15 + 8); j != dword_620FEEB0; j = *(_DWORD *)(j + 8) )
      v15 = j;
    result = this;
    *(_DWORD *)(v14 + 8) = v15;
  }
  return result;
}

/* ===== sub_620E83B0 ===== */
/* 620E83B0..620E852E  382 B */
_BYTE *__thiscall sub_620E83B0(_BYTE *this, int a2)
{
  int v2; // ebx
  _DWORD *v4; // edi
  int v5; // edi
  _DWORD *v6; // eax
  int v7; // eax
  int *v8; // ebp
  int *v9; // edi
  int *v10; // ebx
  _DWORD *v11; // edx
  _DWORD **v12; // eax
  _DWORD *i; // ecx
  int v14; // edx
  int v15; // ecx
  int j; // eax
  _BYTE *result; // eax
  void *v18; // [esp+10h] [ebp-8h]
  int *v19; // [esp+10h] [ebp-8h]
  _BYTE v20[4]; // [esp+14h] [ebp-4h] BYREF

  v2 = a2;
  *this = *(_BYTE *)a2;
  this[1] = *(_BYTE *)(a2 + 1);
  this[8] = *(_BYTE *)(a2 + 8);
  v4 = (_DWORD *)sub_620E8C20(0x14u);
  v4[1] = 0;
  v4[4] = 1;
  v18 = v4;
  std::_Lockit::_Lockit((std::_Lockit *)v20);
  if ( !dword_620FEEB0 )
  {
    dword_620FEEB0 = (int)v4;
    *v4 = 0;
    v18 = 0;
    *(_DWORD *)(dword_620FEEB0 + 8) = 0;
  }
  ++dword_620FEEB4;
  std::_Lockit::~_Lockit((std::_Lockit *)v20);
  if ( v18 )
    sub_620E8C50(v18);
  v5 = dword_620FEEB0;
  v6 = (_DWORD *)sub_620E8C20(0x14u);
  v6[1] = v5;
  v6[4] = 0;
  *((_DWORD *)this + 1) = v6;
  *((_DWORD *)this + 3) = 0;
  *v6 = v6;
  *(_DWORD *)(*((_DWORD *)this + 1) + 8) = *((_DWORD *)this + 1);
  v7 = dword_620FEEB0;
  v8 = (int *)*((_DWORD *)this + 1);
  v9 = *(int **)(*(_DWORD *)(a2 + 4) + 4);
  v19 = v9;
  if ( v9 != (int *)dword_620FEEB0 )
  {
    do
    {
      v10 = (int *)sub_620E7220((int)v8, v9[4]);
      if ( v19 == v9 )
        v19 = v10;
      v10[2] = (int)sub_620E70B0((_DWORD *)v9[2], v10);
      sub_620E72C0(v10 + 3, v9 + 3);
      *v8 = (int)v10;
      v9 = (int *)*v9;
      v7 = dword_620FEEB0;
      v8 = v10;
    }
    while ( v9 != (int *)dword_620FEEB0 );
    v2 = a2;
  }
  *v8 = v7;
  *(_DWORD *)(*((_DWORD *)this + 1) + 4) = v19;
  *((_DWORD *)this + 3) = *(_DWORD *)(v2 + 12);
  v11 = (_DWORD *)*((_DWORD *)this + 1);
  v12 = (_DWORD **)v11[1];
  if ( v12 == (_DWORD **)dword_620FEEB0 )
  {
    *v11 = v11;
    *(_DWORD *)(*((_DWORD *)this + 1) + 8) = *((_DWORD *)this + 1);
    return this;
  }
  else
  {
    for ( i = *v12; i != (_DWORD *)dword_620FEEB0; i = (_DWORD *)*i )
      v12 = (_DWORD **)i;
    *v11 = v12;
    v14 = *((_DWORD *)this + 1);
    v15 = *(_DWORD *)(v14 + 4);
    for ( j = *(_DWORD *)(v15 + 8); j != dword_620FEEB0; j = *(_DWORD *)(j + 8) )
      v15 = j;
    result = this;
    *(_DWORD *)(v14 + 8) = v15;
  }
  return result;
}

/* ===== sub_620E8530 ===== */
/* 620E8530..620E864E  286 B */
char __cdecl sub_620E8530(int a1, int a2, int a3)
{
  int v3; // ebp
  int v4; // esi
  int v5; // edi
  int v6; // eax
  int v7; // ebx
  int v8; // edi
  signed int v9; // eax
  _DWORD v11[4]; // [esp-88h] [ebp-ACh] BYREF
  char v12; // [esp-78h] [ebp-9Ch]
  int v13; // [esp-74h] [ebp-98h]
  int v14; // [esp-70h] [ebp-94h]
  int v15; // [esp-6Ch] [ebp-90h]
  _DWORD v16[4]; // [esp-68h] [ebp-8Ch] BYREF
  char v17; // [esp-58h] [ebp-7Ch]
  int v18; // [esp-54h] [ebp-78h]
  int v19; // [esp-50h] [ebp-74h]
  int v20; // [esp-4Ch] [ebp-70h]
  _DWORD v21[4]; // [esp-48h] [ebp-6Ch] BYREF
  char v22; // [esp-38h] [ebp-5Ch]
  int v23; // [esp-28h] [ebp-4Ch]
  _DWORD v24[4]; // [esp-24h] [ebp-48h] BYREF
  char v25; // [esp-14h] [ebp-38h]
  int v26; // [esp-10h] [ebp-34h]
  int v27; // [esp-Ch] [ebp-30h]
  int v28; // [esp-8h] [ebp-2Ch]
  int v29; // [esp-4h] [ebp-28h]
  _DWORD *v30; // [esp+10h] [ebp-14h]
  _DWORD *v31; // [esp+14h] [ebp-10h]
  int v32; // [esp+20h] [ebp-4h]

  v3 = a2;
  v4 = a1;
  v5 = a2 - a1;
  v6 = a2 - a1;
  LOBYTE(v6) = (a2 - a1) & 0xE0;
  if ( v6 > 512 )
  {
    v7 = a3;
    do
    {
      v29 = v7;
      v23 = v7;
      sub_620E8200(v21, v3 - 32);
      v30 = v16;
      v32 = 0;
      sub_620E8200(v16, v4 + 32 * ((v5 >> 5) / 2));
      LOBYTE(v32) = 1;
      v31 = v11;
      sub_620E8200(v11, v4);
      v32 = -1;
      sub_620E8810(
        v24,
        v11[0],
        v11[1],
        v11[2],
        v11[3],
        v12,
        v13,
        v14,
        v15,
        v16[0],
        v16[1],
        v16[2],
        v16[3],
        v17,
        v18,
        v19,
        v20,
        v21[0],
        v21[1],
        v21[2],
        v21[3],
        v22);
      v7 = a3;
      v8 = sub_620E89B0(v4, v3, v24[0], v24[1], v24[2], v24[3], v25, v26, v27, v28);
      v9 = v8 - v4;
      LOBYTE(v9) = (v8 - v4) & 0xE0;
      v29 = 0;
      v28 = a3;
      if ( (int)((v3 - v8) & 0xFFFFFFE0) > v9 )
      {
        LOBYTE(v6) = sub_620E8530(v4, v8, v28);
        v4 = v8;
      }
      else
      {
        LOBYTE(v6) = sub_620E8530(v8, v3, v28);
        v3 = v8;
      }
      v5 = v3 - v4;
    }
    while ( (int)((v3 - v4) & 0xFFFFFFE0) > 512 );
  }
  return v6;
}

/* ===== sub_620E8650 ===== */
/* 620E8650..620E8802  434 B */
void __cdecl sub_620E8650(
        int a1,
        unsigned int a2,
        unsigned int a3,
        int a4,
        int a5,
        __int16 a6,
        _DWORD *a7,
        int a8,
        int a9)
{
  int v9; // ecx
  int v10; // edx
  int i; // edi
  int v12; // eax
  unsigned int v13; // eax
  unsigned int v14; // ebx
  unsigned int v15; // esi
  int v16; // esi
  int v17; // esi
  _DWORD *v18; // ecx
  _DWORD *v19; // edi
  int v20; // edi
  int v21; // esi
  void *v22; // esi
  int v23; // [esp+10h] [ebp-10h] BYREF
  int v24; // [esp+1Ch] [ebp-4h]

  v9 = a1;
  v10 = a5;
  v24 = 0;
  for ( i = a1 + 12; ; v9 = i - 12 )
  {
    v12 = *(_DWORD *)(i - 32);
    i -= 32;
    if ( v10 > v12 )
      break;
    if ( v10 >= v12 )
    {
      v13 = *(_DWORD *)(i - 12);
      v14 = a2;
      if ( a2 < v13 )
        goto LABEL_11;
      if ( a2 <= v13 )
      {
        v15 = a3;
        if ( a3 <= *(_DWORD *)(i - 8) )
          goto LABEL_12;
      }
    }
    *(_DWORD *)v9 = *(_DWORD *)(i - 12);
    *(_DWORD *)(v9 + 4) = *(_DWORD *)(i - 12 + 4);
    *(_DWORD *)(v9 + 8) = *(_DWORD *)(i - 12 + 8);
    *(_DWORD *)(v9 + 12) = *(_DWORD *)i;
    v16 = v9 + 16;
    if ( v9 + 16 != i + 4 )
    {
      sub_620E5930((_DWORD *)(v9 + 16), &a1, **(_DWORD ***)(v9 + 20), *(_DWORD **)(v9 + 20));
      *(_BYTE *)(v16 + 1) = *(_BYTE *)(i + 5);
      sub_620E6A00((_DWORD *)v16, i + 4);
      v10 = a5;
    }
  }
  v14 = a2;
LABEL_11:
  v15 = a3;
LABEL_12:
  *(_DWORD *)v9 = v14;
  *(_DWORD *)(v9 + 4) = v15;
  *(_DWORD *)(v9 + 8) = a4;
  v17 = v9 + 16;
  *(_DWORD *)(v9 + 12) = v10;
  if ( (__int16 *)(v9 + 16) != &a6 )
  {
    sub_620E5930((_DWORD *)(v9 + 16), &a1, **(_DWORD ***)(v9 + 20), *(_DWORD **)(v9 + 20));
    v18 = a7;
    v19 = *(_DWORD **)(v17 + 4);
    *(_BYTE *)(v17 + 1) = HIBYTE(a6);
    v19[1] = sub_620E70B0((_DWORD *)v18[1], v19);
    v20 = *(_DWORD *)(v17 + 4);
    *(_DWORD *)(v17 + 12) = a9;
    if ( *(_DWORD *)(v20 + 4) == dword_620FEEB0 )
    {
      *(_DWORD *)v20 = v20;
      *(_DWORD *)(*(_DWORD *)(v17 + 4) + 8) = *(_DWORD *)(v17 + 4);
    }
    else
    {
      *(_DWORD *)v20 = sub_620E71A0(*(_DWORD ***)(v20 + 4));
      v21 = *(_DWORD *)(v17 + 4);
      *(_DWORD *)(v21 + 8) = sub_620E8030(*(_DWORD *)(v21 + 4));
    }
  }
  v24 = -1;
  sub_620E5930(&a6, &v23, (_DWORD *)*a7, a7);
  sub_620E8C50(a7);
  a7 = 0;
  a9 = 0;
  v22 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&a1);
  if ( !--dword_620FEEB4 )
  {
    v22 = (void *)dword_620FEEB0;
    dword_620FEEB0 = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&a1);
  if ( v22 )
    sub_620E8C50(v22);
}

/* ===== sub_620E8810 ===== */
/* 620E8810..620E89AC  412 B */
int __cdecl sub_620E8810(
        int a1,
        unsigned int a2,
        unsigned int a3,
        int a4,
        int a5,
        char a6,
        int a7,
        int a8,
        int a9,
        unsigned int a10,
        unsigned int a11,
        int a12,
        int a13,
        char a14,
        int a15,
        int a16,
        int a17,
        unsigned int a18,
        unsigned int a19,
        int a20,
        int a21,
        char a22)
{
  unsigned int *v22; // eax

  if ( a5 > a13 || a5 >= a13 && (a2 < a10 || a2 <= a10 && a3 <= a11) )
  {
    if ( a5 > a21 || a5 >= a21 && (a2 < a18 || a2 <= a18 && a3 <= a19) )
    {
      if ( a13 > a21 || a13 >= a21 && (a10 < a18 || a10 <= a18 && a11 <= a19) )
        v22 = &a10;
      else
        v22 = &a18;
    }
    else
    {
      v22 = &a2;
    }
  }
  else if ( a13 > a21 || a13 >= a21 && (a10 < a18 || a10 <= a18 && a11 <= a19) )
  {
    if ( a5 > a21 || a5 >= a21 && (a2 < a18 || a2 <= a18 && a3 <= a19) )
      v22 = &a2;
    else
      v22 = &a18;
  }
  else
  {
    v22 = &a10;
  }
  *(_DWORD *)a1 = *v22;
  *(_DWORD *)(a1 + 4) = v22[1];
  *(_DWORD *)(a1 + 8) = v22[2];
  *(_DWORD *)(a1 + 12) = v22[3];
  sub_620E83B0((_BYTE *)(a1 + 16), (int)(v22 + 4));
  sub_620E5490((int)&a6);
  sub_620E5490((int)&a14);
  sub_620E5490((int)&a22);
  return a1;
}

/* ===== sub_620E89B0 ===== */
/* 620E89B0..620E8B56  422 B */
unsigned int *__cdecl sub_620E89B0(
        unsigned int *a1,
        unsigned int *a2,
        unsigned int a3,
        unsigned int a4,
        int a5,
        int a6,
        int a7,
        _DWORD *a8,
        int a9,
        int a10)
{
  unsigned int *v10; // ebp
  unsigned int v11; // edx
  int v12; // ecx
  unsigned int v13; // edi
  unsigned int *v14; // esi
  int i; // ebx
  int v16; // eax
  int v17; // eax
  unsigned int v18; // eax
  void *v19; // esi
  unsigned int v21; // [esp+10h] [ebp-2Ch]
  unsigned int v22; // [esp+14h] [ebp-28h]
  unsigned int v23; // [esp+18h] [ebp-24h]
  unsigned int v24; // [esp+1Ch] [ebp-20h]
  _BYTE v25[16]; // [esp+20h] [ebp-1Ch] BYREF
  int v26; // [esp+38h] [ebp-4h]

  v10 = a1;
  v11 = a4;
  v12 = a6;
  v13 = a3;
  v14 = a2;
  v26 = 0;
  for ( i = (int)(a1 + 4); ; i += 32 )
  {
    while ( 1 )
    {
      v16 = v10[3];
      if ( v16 > v12 || v16 >= v12 && (*v10 < v13 || *v10 <= v13 && v10[1] <= v11) )
        break;
      v10 += 8;
      i += 32;
    }
    while ( 1 )
    {
      v17 = *(v14 - 5);
      v14 -= 8;
      if ( v12 > v17 )
        break;
      if ( v12 >= v17 )
      {
        if ( v13 < *v14 )
          break;
        if ( v13 <= *v14 )
        {
          v18 = v14[1];
          if ( v11 < v18 || v11 <= v18 )
            break;
        }
      }
    }
    if ( v14 <= v10 )
      break;
    v21 = *v10;
    v22 = v10[1];
    v23 = v10[2];
    v24 = v10[3];
    sub_620E83B0(v25, i);
    LOBYTE(v26) = 1;
    *v10 = *v14;
    v10[1] = v14[1];
    v10[2] = v14[2];
    v10[3] = v14[3];
    sub_620E5D60(i, (int)(v14 + 4));
    *v14 = v21;
    v14[1] = v22;
    v14[2] = v23;
    v14[3] = v24;
    sub_620E5D60((int)(v14 + 4), (int)v25);
    LOBYTE(v26) = 0;
    sub_620E5490((int)v25);
    v11 = a4;
    v12 = a6;
    v13 = a3;
    v10 += 8;
  }
  v26 = -1;
  sub_620E5930(&a7, &a1, (_DWORD *)*a8, a8);
  sub_620E8C50(a8);
  a8 = 0;
  a10 = 0;
  v19 = 0;
  std::_Lockit::_Lockit((std::_Lockit *)&a1);
  if ( !--dword_620FEEB4 )
  {
    v19 = (void *)dword_620FEEB0;
    dword_620FEEB0 = 0;
  }
  std::_Lockit::~_Lockit((std::_Lockit *)&a1);
  if ( v19 )
    sub_620E8C50(v19);
  return v10;
}

/* ===== sub_620E8B60 ===== */
/* 620E8B60..620E8B6A  10 B */
void sub_620E8B60()
{
  sub_620E8B70();
  JUMPOUT(0x620E8B80);
}

/* ===== sub_620E8B70 ===== */
/* 620E8B70..620E8C17  167 B */
int *sub_620E8B70()
{
  char *v0; // eax
  char *v1; // edx

  dword_620FEEB8[0] = (int)&off_620F7474;
  InitializeCriticalSection((LPCRITICAL_SECTION)&dword_620FEEB8[1]);
  v0 = (char *)malloc(0x2000u);
  v1 = v0 + 8160;
  dword_620FEEB8[7] = (int)v0;
  dword_620FEEB8[8] = (int)v0;
  do
  {
    *((_DWORD *)v0 + 7) = v0 + 32;
    v0 += 32;
  }
  while ( v0 != v1 );
  *((_DWORD *)v0 + 7) = 0;
  return dword_620FEEB8;
}

/* ===== sub_620E8C20 ===== */
/* 620E8C20..620E8C44  36 B */
void *__cdecl sub_620E8C20(size_t Size)
{
  void *result; // eax

  if ( Size > 0x20 )
    return malloc(Size);
  result = (void *)sub_620E8CA0(Size);
  if ( !result )
    return malloc(Size);
  return result;
}

/* ===== sub_620E8C50 ===== */
/* 620E8C50..620E8C73  35 B */
void __cdecl sub_620E8C50(LPVOID lpMem)
{
  if ( lpMem )
  {
    if ( sub_620E8CE0(lpMem) )
      sub_620E95AE(lpMem);
  }
}

/* ===== _DllMain@12 ===== */
/* 620E8C80..620E8C9A  26 B */
BOOL __stdcall DllMain(HINSTANCE hinstDLL, DWORD fdwReason, LPVOID lpvReserved)
{
  if ( fdwReason == 1 )
    OutputDebugStringA(OutputString);
  return 1;
}

/* ===== sub_620E8CA0 ===== */
/* 620E8CA0..620E8CDD  61 B */
int __thiscall sub_620E8CA0(int this, unsigned int a2)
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

/* ===== sub_620E8CE0 ===== */
/* 620E8CE0..620E8D34  84 B */
int __thiscall sub_620E8CE0(int this, unsigned int a2)
{
  unsigned int v3; // ecx
  div_t v4; // rax

  v3 = *(_DWORD *)(this + 28);
  if ( a2 < v3 )
    return -1;
  v4 = div(a2 - v3, 32);
  if ( v4.rem || v4.quot >= 256 )
    return -1;
  EnterCriticalSection((LPCRITICAL_SECTION)(this + 4));
  *(_DWORD *)(a2 + 28) = *(_DWORD *)(this + 32);
  *(_DWORD *)(this + 32) = a2;
  LeaveCriticalSection((LPCRITICAL_SECTION)(this + 4));
  return 0;
}

/* ===== GetVersionExA ===== */
/* 620E8D80..620E8D86  6 B */
// attributes: thunk
BOOL __stdcall GetVersionExA(LPOSVERSIONINFOA lpVersionInformation)
{
  return __imp_GetVersionExA(lpVersionInformation);
}

/* ===== SetCurrentDirectoryA ===== */
/* 620E8D86..620E8D8C  6 B */
// attributes: thunk
BOOL __stdcall SetCurrentDirectoryA(LPCSTR lpPathName)
{
  return __imp_SetCurrentDirectoryA(lpPathName);
}

/* ===== GetModuleFileNameA ===== */
/* 620E8D8C..620E8D92  6 B */
// attributes: thunk
DWORD __stdcall GetModuleFileNameA(HMODULE hModule, LPSTR lpFilename, DWORD nSize)
{
  return __imp_GetModuleFileNameA(hModule, lpFilename, nSize);
}

/* ===== WaitForSingleObject ===== */
/* 620E8D92..620E8D98  6 B */
// attributes: thunk
DWORD __stdcall WaitForSingleObject(HANDLE hHandle, DWORD dwMilliseconds)
{
  return __imp_WaitForSingleObject(hHandle, dwMilliseconds);
}

/* ===== DeleteCriticalSection ===== */
/* 620E8D98..620E8D9E  6 B */
// attributes: thunk
void __stdcall DeleteCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
{
  __imp_DeleteCriticalSection(lpCriticalSection);
}

/* ===== InitializeCriticalSection ===== */
/* 620E8D9E..620E8DA4  6 B */
// attributes: thunk
void __stdcall InitializeCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
{
  __imp_InitializeCriticalSection(lpCriticalSection);
}

/* ===== OutputDebugStringA ===== */
/* 620E8DA4..620E8DAA  6 B */
// attributes: thunk
void __stdcall OutputDebugStringA(LPCSTR lpOutputString)
{
  __imp_OutputDebugStringA(lpOutputString);
}

/* ===== LeaveCriticalSection ===== */
/* 620E8DAA..620E8DB0  6 B */
// attributes: thunk
void __stdcall LeaveCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
{
  __imp_LeaveCriticalSection(lpCriticalSection);
}

/* ===== EnterCriticalSection ===== */
/* 620E8DB0..620E8DB6  6 B */
// attributes: thunk
void __stdcall EnterCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
{
  __imp_EnterCriticalSection(lpCriticalSection);
}

/* ===== RegisterWindowMessageA ===== */
/* 620E8DB6..620E8DBC  6 B */
// attributes: thunk
UINT __stdcall RegisterWindowMessageA(LPCSTR lpString)
{
  return __imp_RegisterWindowMessageA(lpString);
}

/* ===== PeekMessageA ===== */
/* 620E8DBC..620E8DC2  6 B */
// attributes: thunk
BOOL __stdcall PeekMessageA(LPMSG lpMsg, HWND hWnd, UINT wMsgFilterMin, UINT wMsgFilterMax, UINT wRemoveMsg)
{
  return __imp_PeekMessageA(lpMsg, hWnd, wMsgFilterMin, wMsgFilterMax, wRemoveMsg);
}

/* ===== DestroyWindow ===== */
/* 620E8DC2..620E8DC8  6 B */
// attributes: thunk
BOOL __stdcall DestroyWindow(HWND hWnd)
{
  return __imp_DestroyWindow(hWnd);
}

/* ===== IsWindow ===== */
/* 620E8DC8..620E8DCE  6 B */
// attributes: thunk
BOOL __stdcall IsWindow(HWND hWnd)
{
  return __imp_IsWindow(hWnd);
}

/* ===== CharPrevExA ===== */
/* 620E8DCE..620E8DD4  6 B */
// attributes: thunk
LPSTR __stdcall CharPrevExA(WORD CodePage, LPCSTR lpStart, LPCSTR lpCurrentChar, DWORD dwFlags)
{
  return __imp_CharPrevExA(CodePage, lpStart, lpCurrentChar, dwFlags);
}

/* ===== LoadAcceleratorsA ===== */
/* 620E8DD4..620E8DDA  6 B */
// attributes: thunk
HACCEL __stdcall LoadAcceleratorsA(HINSTANCE hInstance, LPCSTR lpTableName)
{
  return __imp_LoadAcceleratorsA(hInstance, lpTableName);
}

/* ===== CreateWindowExA ===== */
/* 620E8DDA..620E8DE0  6 B */
// attributes: thunk
HWND __stdcall CreateWindowExA(
        DWORD dwExStyle,
        LPCSTR lpClassName,
        LPCSTR lpWindowName,
        DWORD dwStyle,
        int X,
        int Y,
        int nWidth,
        int nHeight,
        HWND hWndParent,
        HMENU hMenu,
        HINSTANCE hInstance,
        LPVOID lpParam)
{
  return __imp_CreateWindowExA(
           dwExStyle,
           lpClassName,
           lpWindowName,
           dwStyle,
           X,
           Y,
           nWidth,
           nHeight,
           hWndParent,
           hMenu,
           hInstance,
           lpParam);
}

/* ===== AdjustWindowRect ===== */
/* 620E8DE0..620E8DE6  6 B */
// attributes: thunk
BOOL __stdcall AdjustWindowRect(LPRECT lpRect, DWORD dwStyle, BOOL bMenu)
{
  return __imp_AdjustWindowRect(lpRect, dwStyle, bMenu);
}

/* ===== SetRect ===== */
/* 620E8DE6..620E8DEC  6 B */
// attributes: thunk
BOOL __stdcall SetRect(LPRECT lprc, int xLeft, int yTop, int xRight, int yBottom)
{
  return __imp_SetRect(lprc, xLeft, yTop, xRight, yBottom);
}

/* ===== RegisterClassExA ===== */
/* 620E8DEC..620E8DF2  6 B */
// attributes: thunk
ATOM __stdcall RegisterClassExA(const WNDCLASSEXA *a1)
{
  return __imp_RegisterClassExA(a1);
}

/* ===== DispatchMessageA ===== */
/* 620E8DF2..620E8DF8  6 B */
// attributes: thunk
LRESULT __stdcall DispatchMessageA(const MSG *lpMsg)
{
  return __imp_DispatchMessageA(lpMsg);
}

/* ===== TranslateMessage ===== */
/* 620E8DF8..620E8DFE  6 B */
// attributes: thunk
BOOL __stdcall TranslateMessage(const MSG *lpMsg)
{
  return __imp_TranslateMessage(lpMsg);
}

/* ===== TranslateAcceleratorA ===== */
/* 620E8DFE..620E8E04  6 B */
// attributes: thunk
int __stdcall TranslateAcceleratorA(HWND hWnd, HACCEL hAccTable, LPMSG lpMsg)
{
  return __imp_TranslateAcceleratorA(hWnd, hAccTable, lpMsg);
}

/* ===== GetMessageA ===== */
/* 620E8E04..620E8E0A  6 B */
// attributes: thunk
BOOL __stdcall GetMessageA(LPMSG lpMsg, HWND hWnd, UINT wMsgFilterMin, UINT wMsgFilterMax)
{
  return __imp_GetMessageA(lpMsg, hWnd, wMsgFilterMin, wMsgFilterMax);
}

/* ===== ShowWindow ===== */
/* 620E8E0A..620E8E10  6 B */
// attributes: thunk
BOOL __stdcall ShowWindow(HWND hWnd, int nCmdShow)
{
  return __imp_ShowWindow(hWnd, nCmdShow);
}

/* ===== DefWindowProcA ===== */
/* 620E8E10..620E8E16  6 B */
// attributes: thunk
LRESULT __stdcall DefWindowProcA(HWND hWnd, UINT Msg, WPARAM wParam, LPARAM lParam)
{
  return __imp_DefWindowProcA(hWnd, Msg, wParam, lParam);
}

/* ===== GetWindowRect ===== */
/* 620E8E16..620E8E1C  6 B */
// attributes: thunk
BOOL __stdcall GetWindowRect(HWND hWnd, LPRECT lpRect)
{
  return __imp_GetWindowRect(hWnd, lpRect);
}

/* ===== PostQuitMessage ===== */
/* 620E8E1C..620E8E22  6 B */
// attributes: thunk
void __stdcall PostQuitMessage(int nExitCode)
{
  __imp_PostQuitMessage(nExitCode);
}

/* ===== PostMessageA ===== */
/* 620E8E22..620E8E28  6 B */
// attributes: thunk
BOOL __stdcall PostMessageA(HWND hWnd, UINT Msg, WPARAM wParam, LPARAM lParam)
{
  return __imp_PostMessageA(hWnd, Msg, wParam, lParam);
}

/* ===== SetActiveWindow ===== */
/* 620E8E28..620E8E2E  6 B */
// attributes: thunk
HWND __stdcall SetActiveWindow(HWND hWnd)
{
  return __imp_SetActiveWindow(hWnd);
}

/* ===== GetClientRect ===== */
/* 620E8E2E..620E8E34  6 B */
// attributes: thunk
BOOL __stdcall GetClientRect(HWND hWnd, LPRECT lpRect)
{
  return __imp_GetClientRect(hWnd, lpRect);
}

/* ===== GetWindowTextA ===== */
/* 620E8E34..620E8E3A  6 B */
// attributes: thunk
int __stdcall GetWindowTextA(HWND hWnd, LPSTR lpString, int nMaxCount)
{
  return __imp_GetWindowTextA(hWnd, lpString, nMaxCount);
}

/* ===== IsIconic ===== */
/* 620E8E3A..620E8E40  6 B */
// attributes: thunk
BOOL __stdcall IsIconic(HWND hWnd)
{
  return __imp_IsIconic(hWnd);
}

/* ===== SetWindowPos ===== */
/* 620E8E40..620E8E46  6 B */
// attributes: thunk
BOOL __stdcall SetWindowPos(HWND hWnd, HWND hWndInsertAfter, int X, int Y, int cx, int cy, UINT uFlags)
{
  return __imp_SetWindowPos(hWnd, hWndInsertAfter, X, Y, cx, cy, uFlags);
}

/* ===== SetWindowTextA ===== */
/* 620E8E46..620E8E4C  6 B */
// attributes: thunk
BOOL __stdcall SetWindowTextA(HWND hWnd, LPCSTR lpString)
{
  return __imp_SetWindowTextA(hWnd, lpString);
}

/* ===== SendMessageA ===== */
/* 620E8E4C..620E8E52  6 B */
// attributes: thunk
LRESULT __stdcall SendMessageA(HWND hWnd, UINT Msg, WPARAM wParam, LPARAM lParam)
{
  return __imp_SendMessageA(hWnd, Msg, wParam, lParam);
}

/* ===== DrawMenuBar ===== */
/* 620E8E52..620E8E58  6 B */
// attributes: thunk
BOOL __stdcall DrawMenuBar(HWND hWnd)
{
  return __imp_DrawMenuBar(hWnd);
}

/* ===== GetMenu ===== */
/* 620E8E58..620E8E5E  6 B */
// attributes: thunk
HMENU __stdcall GetMenu(HWND hWnd)
{
  return __imp_GetMenu(hWnd);
}

/* ===== GetSystemMenu ===== */
/* 620E8E5E..620E8E64  6 B */
// attributes: thunk
HMENU __stdcall GetSystemMenu(HWND hWnd, BOOL bRevert)
{
  return __imp_GetSystemMenu(hWnd, bRevert);
}

/* ===== SetMenu ===== */
/* 620E8E64..620E8E6A  6 B */
// attributes: thunk
BOOL __stdcall SetMenu(HWND hWnd, HMENU hMenu)
{
  return __imp_SetMenu(hWnd, hMenu);
}

/* ===== SetCapture ===== */
/* 620E8E6A..620E8E70  6 B */
// attributes: thunk
HWND __stdcall SetCapture(HWND hWnd)
{
  return __imp_SetCapture(hWnd);
}

/* ===== ReleaseCapture ===== */
/* 620E8E70..620E8E76  6 B */
// attributes: thunk
BOOL __stdcall ReleaseCapture()
{
  return __imp_ReleaseCapture();
}

/* ===== ClientToScreen ===== */
/* 620E8E76..620E8E7C  6 B */
// attributes: thunk
BOOL __stdcall ClientToScreen(HWND hWnd, LPPOINT lpPoint)
{
  return __imp_ClientToScreen(hWnd, lpPoint);
}

/* ===== ScreenToClient ===== */
/* 620E8E7C..620E8E82  6 B */
// attributes: thunk
BOOL __stdcall ScreenToClient(HWND hWnd, LPPOINT lpPoint)
{
  return __imp_ScreenToClient(hWnd, lpPoint);
}

/* ===== GetDC ===== */
/* 620E8E82..620E8E88  6 B */
// attributes: thunk
HDC __stdcall GetDC(HWND hWnd)
{
  return __imp_GetDC(hWnd);
}

/* ===== ReleaseDC ===== */
/* 620E8E88..620E8E8E  6 B */
// attributes: thunk
int __stdcall ReleaseDC(HWND hWnd, HDC hDC)
{
  return __imp_ReleaseDC(hWnd, hDC);
}

/* ===== SystemParametersInfoA ===== */
/* 620E8E8E..620E8E94  6 B */
// attributes: thunk
BOOL __stdcall SystemParametersInfoA(UINT uiAction, UINT uiParam, PVOID pvParam, UINT fWinIni)
{
  return __imp_SystemParametersInfoA(uiAction, uiParam, pvParam, fWinIni);
}

/* ===== wsprintfA ===== */
/* 620E8E94..620E8E9A  6 B */
/* 反编译返回空 */

/* ===== SetFocus ===== */
/* 620E8E9A..620E8EA0  6 B */
// attributes: thunk
HWND __stdcall SetFocus(HWND hWnd)
{
  return __imp_SetFocus(hWnd);
}

/* ===== SetWindowLongA ===== */
/* 620E8EA0..620E8EA6  6 B */
// attributes: thunk
LONG __stdcall SetWindowLongA(HWND hWnd, int nIndex, LONG dwNewLong)
{
  return __imp_SetWindowLongA(hWnd, nIndex, dwNewLong);
}

/* ===== GetCursorPos ===== */
/* 620E8EA6..620E8EAC  6 B */
// attributes: thunk
BOOL __stdcall GetCursorPos(LPPOINT lpPoint)
{
  return __imp_GetCursorPos(lpPoint);
}

/* ===== OpenIcon ===== */
/* 620E8EAC..620E8EB2  6 B */
// attributes: thunk
BOOL __stdcall OpenIcon(HWND hWnd)
{
  return __imp_OpenIcon(hWnd);
}

/* ===== CloseWindow ===== */
/* 620E8EB2..620E8EB8  6 B */
// attributes: thunk
BOOL __stdcall CloseWindow(HWND hWnd)
{
  return __imp_CloseWindow(hWnd);
}

/* ===== CoInitializeEx ===== */
/* 620E8EB8..620E8EBE  6 B */
// attributes: thunk
HRESULT __stdcall CoInitializeEx(LPVOID pvReserved, DWORD dwCoInit)
{
  return __imp_CoInitializeEx(pvReserved, dwCoInit);
}

/* ===== CoUninitialize ===== */
/* 620E8EBE..620E8EC4  6 B */
// attributes: thunk
void __stdcall CoUninitialize()
{
  __imp_CoUninitialize();
}

/* ===== ?Logging@@YAXPBD@Z ===== */
/* 620E8EC4..620E8ECA  6 B */
// attributes: thunk
void __cdecl Logging(const char *a1)
{
  __imp_?Logging@@YAXPBD@Z(a1);
}

/* ===== ??1CTimeCounter@@QAE@XZ ===== */
/* 620E8ECA..620E8ED0  6 B */
// attributes: thunk
void __thiscall CTimeCounter::~CTimeCounter(CTimeCounter *this)
{
  __imp_??1CTimeCounter@@QAE@XZ(this);
}

/* ===== ??0CTimeCounter@@QAE@W4CTIMECOUNTER_TYPE@@@Z ===== */
/* 620E8ED0..620E8ED6  6 B */
// attributes: thunk
int __thiscall CTimeCounter::CTimeCounter(void *this, int a2)
{
  return __imp_??0CTimeCounter@@QAE@W4CTIMECOUNTER_TYPE@@@Z(this, a2);
}

/* ===== ??1CMMTimer@@QAE@XZ ===== */
/* 620E8ED6..620E8EDC  6 B */
// attributes: thunk
void __thiscall CMMTimer::~CMMTimer(CMMTimer *this)
{
  __imp_??1CMMTimer@@QAE@XZ(this);
}

/* ===== ?DeleteTimerEvent@CMMTimer@@QAEHPAX@Z ===== */
/* 620E8EDC..620E8EE2  6 B */
// attributes: thunk
int __thiscall CMMTimer::DeleteTimerEvent(CMMTimer *this, void *a2)
{
  return __imp_?DeleteTimerEvent@CMMTimer@@QAEHPAX@Z(this, a2);
}

/* ===== ?GetEventHandle@CMMTimer@@QAEPAXPAX@Z ===== */
/* 620E8EE2..620E8EE8  6 B */
// attributes: thunk
void *__thiscall CMMTimer::GetEventHandle(CMMTimer *this, void *a2)
{
  return __imp_?GetEventHandle@CMMTimer@@QAEPAXPAX@Z(this, a2);
}

/* ===== ?SetTimerEvent@CMMTimer@@QAEPAXKH@Z ===== */
/* 620E8EE8..620E8EEE  6 B */
// attributes: thunk
void *__thiscall CMMTimer::SetTimerEvent(CMMTimer *this, unsigned int a2, int a3)
{
  return __imp_?SetTimerEvent@CMMTimer@@QAEPAXKH@Z(this, a2, a3);
}

/* ===== ??0CMMTimer@@QAE@XZ ===== */
/* 620E8EEE..620E8EF4  6 B */
// attributes: thunk
CMMTimer *__thiscall CMMTimer::CMMTimer(CMMTimer *this)
{
  return __imp_??0CMMTimer@@QAE@XZ(this);
}

/* ===== ??0CD3DCursor@@QAE@XZ ===== */
/* 620E8EF4..620E8EFA  6 B */
// attributes: thunk
CD3DCursor *__thiscall CD3DCursor::CD3DCursor(CD3DCursor *this)
{
  return __imp_??0CD3DCursor@@QAE@XZ(this);
}

/* ===== ?SetCursor@CD3DCursor@@QAEJPAUHWND__@@PAUIDirect3DDevice8@@PBD@Z ===== */
/* 620E8EFA..620E8F00  6 B */
// attributes: thunk
int __thiscall CD3DCursor::SetCursor(CD3DCursor *this, HWND a2, struct IDirect3DDevice8 *a3, const char *a4)
{
  return __imp_?SetCursor@CD3DCursor@@QAEJPAUHWND__@@PAUIDirect3DDevice8@@PBD@Z(this, a2, a3, a4);
}

/* ===== ?InvalidateDevice@CD3DCursor@@QAEJXZ ===== */
/* 620E8F00..620E8F06  6 B */
// attributes: thunk
int __thiscall CD3DCursor::InvalidateDevice(CD3DCursor *this)
{
  return __imp_?InvalidateDevice@CD3DCursor@@QAEJXZ(this);
}

/* ===== ?ValidateDevice@CD3DCursor@@QAEJPAUIDirect3DDevice8@@@Z ===== */
/* 620E8F06..620E8F0C  6 B */
// attributes: thunk
int __thiscall CD3DCursor::ValidateDevice(CD3DCursor *this, struct IDirect3DDevice8 *a2)
{
  return __imp_?ValidateDevice@CD3DCursor@@QAEJPAUIDirect3DDevice8@@@Z(this, a2);
}

/* ===== ??1CD3DCursor@@QAE@XZ ===== */
/* 620E8F0C..620E8F12  6 B */
// attributes: thunk
void __thiscall CD3DCursor::~CD3DCursor(CD3DCursor *this)
{
  __imp_??1CD3DCursor@@QAE@XZ(this);
}

/* ===== ?Update@CD3DCursor@@QAEJM@Z ===== */
/* 620E8F12..620E8F18  6 B */
// attributes: thunk
int __thiscall CD3DCursor::Update(CD3DCursor *this, float a2)
{
  return __imp_?Update@CD3DCursor@@QAEJM@Z(this, a2);
}

/* ===== ?SetCursorPos@CD3DCursor@@QAEXABUtagPOINT@@@Z ===== */
/* 620E8F18..620E8F1E  6 B */
// attributes: thunk
void __thiscall CD3DCursor::SetCursorPos(CD3DCursor *this, const struct tagPOINT *a2)
{
  __imp_?SetCursorPos@CD3DCursor@@QAEXABUtagPOINT@@@Z(this, a2);
}

/* ===== ?Render@CD3DCursor@@QAEJXZ ===== */
/* 620E8F1E..620E8F24  6 B */
// attributes: thunk
int __thiscall CD3DCursor::Render(CD3DCursor *this)
{
  return __imp_?Render@CD3DCursor@@QAEJXZ(this);
}

/* ===== ?FilpToGDICursor@CD3DCursor@@QAEJH@Z ===== */
/* 620E8F24..620E8F2A  6 B */
// attributes: thunk
int __thiscall CD3DCursor::FilpToGDICursor(CD3DCursor *this, int a2)
{
  return __imp_?FilpToGDICursor@CD3DCursor@@QAEJH@Z(this, a2);
}

/* ===== ??_M@YGXPAXIHP6EX0@Z@Z ===== */
/* 620E8F2A..620E8FAA  128 B */
void __stdcall `eh vector destructor iterator'(char *a1, unsigned int a2, int a3, void (__thiscall *a4)(void *))
{
  char *i; // [esp+30h] [ebp+8h]

  for ( i = &a1[a3 * a2]; --a3 >= 0; a4(i) )
    i -= a2;
}

/* ===== ?__ArrayUnwind@@YGXPAXIHP6EX0@Z@Z ===== */
/* 620E8FAA..620E9008  94 B */
void __stdcall __ArrayUnwind(char *a1, unsigned int a2, int a3, void (*a4)(void))
{
  while ( --a3 >= 0 )
  {
    a1 -= a2;
    a4();
  }
}

/* ===== unknown_libname_1 ===== */
/* 620E9008..620E901E  22 B */
// Microsoft VisualC 2-14/net runtime
int __cdecl unknown_libname_1(_DWORD **a1)
{
  if ( **a1 == -529697949 )
    terminate();
  return 0;
}

/* ===== __fpmath ===== */
/* 620E901E..620E9035  23 B */
int _fpmath()
{
  int result; // eax

  _cfltcvt_init();
  dword_620FEEE0 = _ms_p5_mp_test_fdiv();
  result = _setdefaultprecision();
  __asm { fnclex; Clear Exceptions (no wait) }
  return result;
}

/* ===== nullsub_3 ===== */
/* 620E9035..620E9036  1 B */
void nullsub_3()
{
  ;
}

/* ===== __cfltcvt_init ===== */
/* 620E9036..620E906E  56 B */
int (__cdecl *_cfltcvt_init())(int, void *Src, int, size_t Size, int)
{
  int (__cdecl *result)(int, void *, int, size_t, int); // eax

  result = _cfltcvt;
  off_620FB75C[0] = (void (__noreturn *)())_cropzeros;
  off_620FB758[0] = (void (__noreturn *)())_cfltcvt;
  off_620FB760[0] = (void (__noreturn *)())_fassign;
  off_620FB764[0] = (void (__noreturn *)())_forcdecpt;
  off_620FB768[0] = (void (__noreturn *)())_positive;
  off_620FB76C = (void (__noreturn *)())_cfltcvt;
  return result;
}

/* ===== sub_620E906E ===== */
/* 620E906E..620E907E  16 B */
int __cdecl sub_620E906E(int a1)
{
  int result; // eax

  result = dword_620FEEDC;
  dword_620FEEDC = a1;
  return result;
}

/* ===== ?_JumpToContinuation@@YGXPAXPAUEHRegistrationNode@@@Z ===== */
/* 620E907E..620E90AB  45 B */
void __stdcall _JumpToContinuation(
        void (__stdcall *a1)(void *, struct EHRegistrationNode *),
        struct EHRegistrationNode *a2)
{
  a1(a1, a2);
}

/* ===== sub_620E90B2 ===== */
/* 620E90B2..620E90B9  7 B */
// ?_CallMemberFunction0@@YGXPAX0@Z
// doubtful name
// positive sp value has been detected, the output may be wrong!
int __cdecl sub_620E90B2(int a1, int a2)
{
  __int32 v3; // [esp-8h] [ebp-8h]
  _UNKNOWN *retaddr; // [esp+0h] [ebp+0h] BYREF

  return ((int (*)(void))_InterlockedExchange((volatile __int32 *)&retaddr, v3))();
}

/* ===== sub_620E90B9 ===== */
/* 620E90B9..620E90C0  7 B */
// ?_CallMemberFunction0@@YGXPAX0@Z
// doubtful name
// positive sp value has been detected, the output may be wrong!
int __cdecl sub_620E90B9(int a1, int a2)
{
  __int32 v3; // [esp-8h] [ebp-8h]
  _UNKNOWN *retaddr; // [esp+0h] [ebp+0h] BYREF

  return ((int (*)(void))_InterlockedExchange((volatile __int32 *)&retaddr, v3))();
}

/* ===== sub_620E90C0 ===== */
/* 620E90C0..620E90C7  7 B */
// ?_CallMemberFunction0@@YGXPAX0@Z
// doubtful name
// positive sp value has been detected, the output may be wrong!
int __cdecl sub_620E90C0(int a1, int a2)
{
  __int32 v3; // [esp-8h] [ebp-8h]
  _UNKNOWN *retaddr; // [esp+0h] [ebp+0h] BYREF

  return ((int (*)(void))_InterlockedExchange((volatile __int32 *)&retaddr, v3))();
}

/* ===== ?_UnwindNestedFrames@@YGXPAUEHRegistrationNode@@PAUEHExceptionRecord@@@Z ===== */
/* 620E90C7..620E9116  79 B */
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
/* 620E9116..620E914C  54 B */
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
/* 620E914C..620E9166  26 B */
int __stdcall __CxxLongjmpUnwind(_DWORD *a1)
{
  return __FrameUnwindToState(a1[6], 0, a1[10], a1[7]);
}

/* ===== ?_CallCatchBlock2@@YAPAXPAUEHRegistrationNode@@PBU_s_FuncInfo@@PAXHK@Z ===== */
/* 620E9166..620E91BA  84 B */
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
/* 620E91BA..620E91DF  37 B */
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
/* 620E91DF..620E9295  182 B */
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
/* 620E9295..620E930A  117 B */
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
/* 620E930A..620E9385  123 B */
const struct _s_TryBlockMapEntry *__cdecl _GetRangeOfTrysToCheck(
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
        sub_620E9AF9();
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
    sub_620E9AF9();
  return &pTryBlockMap[v9];
}

/* ===== __global_unwind2 ===== */
/* 620E9388..620E93A8  32 B */
void __cdecl _global_unwind2(PVOID TargetFrame)
{
  RtlUnwind(TargetFrame, &gu_return, 0, 0);
}

/* ===== __unwind_handler ===== */
/* 620E93A8..620E93CA  34 B */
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
/* 620E93CA..620E9432  104 B */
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
/* 620E9432..620E9455  35 B */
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
/* 620E9455..620E945E  9 B */
void __stdcall _NLG_Notify1(int a1)
{
  JUMPOUT(0x620E9468);
}

/* ===== __NLG_Notify ===== */
/* 620E945E..620E9476  24 B */
int __userpurge _NLG_Notify@<eax>(int result@<eax>, int a2@<ebp>, int a3)
{
  dword_620FB740[2] = *(_DWORD *)(a2 + 8);
  dword_620FB740[1] = result;
  dword_620FB740[3] = a2;
  return result;
}

/* ===== _sprintf ===== */
/* 620E9476..620E94C8  82 B */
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

/* ===== __ftol ===== */
/* 620E94C8..620E94EF  39 B */
__int64 __usercall _ftol@<edx:eax>(double a1@<st0>)
{
  return (__int64)a1;
}

/* ===== __onexit ===== */
/* 620E94EF..620E956D  126 B */
_onexit_t __cdecl _onexit(_onexit_t Func)
{
  unsigned int v1; // eax
  _onexit_t *v2; // ecx
  int v3; // eax
  char *v4; // eax
  int (__cdecl *v5)(); // esi
  int v6; // ecx

  _lockexit();
  v1 = sub_620EB783(dword_62100618);
  v2 = (_onexit_t *)dword_62100614;
  if ( v1 >= dword_62100614 - (int)dword_62100618 + 4 )
    goto LABEL_5;
  v3 = sub_620EB783(dword_62100618);
  v4 = (char *)sub_620EB454((LPVOID)dword_62100618, v3 + 16);
  if ( v4 )
  {
    v6 = dword_62100614 - (_DWORD)dword_62100618;
    dword_62100618 = v4;
    v2 = (_onexit_t *)&v4[4 * (v6 >> 2)];
    dword_62100614 = (int)v2;
LABEL_5:
    *v2 = Func;
    dword_62100614 += 4;
    v5 = Func;
    goto LABEL_6;
  }
  v5 = 0;
LABEL_6:
  _unlockexit();
  return v5;
}

/* ===== _atexit ===== */
/* 620E956D..620E957F  18 B */
int __cdecl atexit(void (__cdecl *Func)())
{
  return (_onexit((_onexit_t)Func) != 0) - 1;
}

/* ===== ___onexitinit ===== */
/* 620E957F..620E95AE  47 B */
LPCVOID __onexitinit()
{
  _DWORD *v0; // eax
  LPCVOID result; // eax

  v0 = malloc(0x80u);
  dword_62100618 = v0;
  if ( !v0 )
    _amsg_exit(0x18u);
  *v0 = 0;
  result = dword_62100618;
  dword_62100614 = (int)dword_62100618;
  return result;
}

/* ===== sub_620E95AE ===== */
/* 620E95AE..620E9697  233 B */
void __cdecl sub_620E95AE(LPVOID lpMem)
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
    if ( dword_62100608 == 3 )
    {
      _lock(9);
      ms_exc.registration.TryLevel = 0;
      block = __sbh_find_block(lpMem);
      v7 = block;
      if ( block )
        sub_620EBC30(block, lpMem);
      ms_exc.registration.TryLevel = -1;
      _unlock(9);
      v2 = v7 == 0;
    }
    else
    {
      if ( dword_62100608 != 2 )
      {
LABEL_11:
        HeapFree(hHeap, 0, lpMem);
        return;
      }
      _lock(9);
      ms_exc.registration.TryLevel = 1;
      v3 = sub_620ECD82(lpMem, &v4, &v6);
      v5 = v3;
      if ( v3 )
        sub_620ECDD9(v4, v6, v3);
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
/* 620E9697..620E96A9  18 B */
void *__cdecl malloc(size_t Size)
{
  return (void *)_nh_malloc(Size, dword_620FEFA0);
}

/* ===== __nh_malloc ===== */
/* 620E96A9..620E96D5  44 B */
int __cdecl _nh_malloc(size_t Size, int a2)
{
  int result; // eax

  if ( Size > 0xFFFFFFE0 )
    return 0;
  while ( 1 )
  {
    result = sub_620E96D5(Size);
    if ( result || !a2 )
      break;
    if ( !_callnewh(Size) )
      return 0;
  }
  return result;
}

/* ===== sub_620E96D5 ===== */
/* 620E96D5..620E97D1  252 B */
LPVOID __cdecl sub_620E96D5(unsigned int a1)
{
  LPVOID result; // eax
  SIZE_T v2; // esi
  int v3; // eax
  SIZE_T v4; // eax
  void *v5; // [esp+Ch] [ebp-1Ch]
  void *v6; // [esp+Ch] [ebp-1Ch]

  if ( dword_62100608 == 3 )
  {
    if ( a1 <= dword_62100600 )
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
  if ( dword_62100608 != 2 )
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
  if ( v2 > dword_620FD7B4 )
    return HeapAlloc(hHeap, 0, v2);
  _lock(9);
  v6 = (void *)sub_620ECE1E(v2 >> 4);
  _unlock(9);
  result = v6;
  if ( !v6 )
    return HeapAlloc(hHeap, 0, v2);
  return result;
}

/* ===== _div ===== */
/* 620E97D1..620E97F6  37 B */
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
/* 620E97F6..620E98CF  217 B */
int __stdcall _CRT_INIT(int a1, int a2, int a3)
{
  int v3; // ecx
  int v4; // eax

  if ( a2 == 1 )
  {
    dword_620FEEFC = GetVersion();
    if ( !sub_620EB9E6(1) )
      return 0;
    v3 = BYTE1(dword_620FEEFC);
    v4 = (unsigned __int8)dword_620FEEFC;
    dword_620FEEFC = HIWORD(dword_620FEEFC);
    dword_620FEF04 = v4;
    dword_620FEF08 = v3;
    dword_620FEF00 = v3 + (v4 << 8);
    if ( !_mtinit() )
    {
      sub_620EBA43();
      return 0;
    }
    dword_6210061C = (int)GetCommandLineA();
    dword_620FEEE8 = (char *)__crtGetEnvironmentStringsA();
    _ioinit();
    _setargv();
    _setenvp();
    _cinit();
    ++dword_620FEEE4;
  }
  else if ( a2 )
  {
    if ( a2 == 3 )
      _freeptd(0);
  }
  else
  {
    if ( dword_620FEEE4 <= 0 )
      return 0;
    --dword_620FEEE4;
    if ( !dword_620FEF34 )
      _cexit();
    _ioterm();
    _mtterm();
    sub_620EBA43();
  }
  return 1;
}

/* ===== DllEntryPoint ===== */
/* 620E98CF..620E996C  157 B */
BOOL __stdcall DllEntryPoint(HINSTANCE hinstDLL, DWORD fdwReason, LPVOID lpReserved)
{
  bool v4; // zf
  BOOL v6; // eax
  BOOL fdwReasona; // [esp+18h] [ebp+Ch]

  if ( fdwReason )
  {
    if ( fdwReason != 1 && fdwReason != 2 )
      goto LABEL_10;
    if ( dword_62100620 && !dword_62100620(hinstDLL, fdwReason, lpReserved) )
      return 0;
    v4 = _CRT_INIT((int)hinstDLL, fdwReason, (int)lpReserved) == 0;
  }
  else
  {
    v4 = dword_620FEEE4 == 0;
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
        if ( dword_62100620 )
          return dword_62100620(hinstDLL, fdwReason, lpReserved);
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
/* 620E996C..620E999F  51 B */
void __cdecl __noreturn _amsg_exit(DWORD NumberOfBytesWritten)
{
  if ( dword_620FEEF0 == 1 || !dword_620FEEF0 && dword_620FEEF4 == 1 )
    _FF_MSGBANNER();
  _NMSG_WRITE(NumberOfBytesWritten);
  off_620FB750(255);
}

/* ===== __except_handler3 ===== */
/* 620E99A8..620E9A65  189 B */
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
/* 620E9A65..620E9A80  27 B */
int __stdcall _seh_longjmp_unwind(int a1)
{
  return _local_unwind2(*(_DWORD *)(a1 + 24), *(_DWORD *)(a1 + 28));
}

/* ===== ?terminate@@YAXXZ ===== */
/* 620E9A80..620E9AE1  97 B */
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
/* 620E9AE1..620E9AF9  24 B */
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

/* ===== sub_620E9AF9 ===== */
/* 620E9AF9..620E9B4F  86 B */
void __thiscall __noreturn sub_620E9AF9(EXCEPTION_POINTERS *this)
{
  int v1; // [esp-Ch] [ebp-24h] BYREF
  CPPEH_RECORD ms_exc; // [esp+0h] [ebp-18h]

  ms_exc.registration.ScopeTable = stru_620F74E0;
  ms_exc.registration.ExceptionHandler = _except_handler3;
  ms_exc.registration.Next = (struct _EH3_EXCEPTION_REGISTRATION *)NtCurrentTeb()->NtTib.ExceptionList;
  ms_exc.exc_ptr = this;
  ms_exc.old_esp = (DWORD)&v1;
  ms_exc.registration.TryLevel = 0;
  if ( off_620FB754 )
  {
    ms_exc.registration.TryLevel = 1;
    off_620FB754();
  }
  ms_exc.registration.TryLevel = -1;
  terminate();
}

/* ===== __setdefaultprecision ===== */
/* 620E9B4F..620E9B61  18 B */
unsigned int _setdefaultprecision()
{
  return _controlfp(0x10000u, 0x30000u);
}

/* ===== __ms_p5_test_fdiv ===== */
/* 620E9B61..620E9B9F  62 B */
BOOL _ms_p5_test_fdiv()
{
  return 4195835.0 - 4195835.0 / 3145727.0 * 3145727.0 > 1.0;
}

/* ===== __ms_p5_mp_test_fdiv ===== */
/* 620E9B9F..620E9BC8  41 B */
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
/* 620E9BC8..620E9C22  90 B */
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
        v2 = *((_BYTE *)off_620FD93C + 2 * *v1) & 4;
      else
        v2 = _isctype(*v1, 4);
    }
    while ( v2 );
  }
  result = *v1;
  *v1 = byte_620FD934;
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
/* 620E9C88..620E9CC6  62 B */
_DWORD *__cdecl _fassign(int a1, _DWORD *a2, int a3)
{
  _DWORD *result; // eax
  _DWORD v4[2]; // [esp+0h] [ebp-8h] BYREF

  if ( a1 )
  {
    sub_620EE485(v4, a3);
    result = a2;
    *a2 = v4[0];
    a2[1] = v4[1];
  }
  else
  {
    sub_620EE4E0(&a3, a3);
    result = a2;
    *a2 = a3;
  }
  return result;
}

/* ===== __cftoe ===== */
/* 620E9CC6..620E9D27  97 B */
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
/* 620E9D27..620E9DE9  194 B */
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
    *++v5 = byte_620FD934;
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
/* 620E9DE9..620E9E3E  85 B */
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
/* 620E9E3E..620E9EE5  167 B */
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
    *v8 = byte_620FD934;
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
/* 620E9EE5..620E9F78  147 B */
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
/* 620E9F78..620E9FC9  81 B */
char *__cdecl _cfltcvt(double *a1, char *Src, int a3, size_t Size, int a5)
{
  if ( a3 == 101 || a3 == 69 )
    return (char *)_cftoe(a1, (int)Src, Size, a5);
  if ( a3 == 102 )
    return _cftof(a1, Src, Size);
  return _cftog(a1, Src, Size, a5);
}

/* ===== __shift ===== */
/* 620E9FC9..620E9FEE  37 B */
void __cdecl _shift(const char *Src, int a2)
{
  size_t v2; // eax

  if ( a2 )
  {
    v2 = strlen(Src);
    memcpy((void *)&Src[a2], Src, v2 + 1);
  }
}

/* ===== ___InternalCxxFrameHandler ===== */
/* 620E9FEE..620EA089  155 B */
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
    sub_620E9AF9(v8);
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
/* 620EA089..620EA23C  435 B */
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
    sub_620E9AF9(v8);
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
      sub_620E9AF9(v14);
    if ( v9->ExceptionCode != -529697949 )
      goto LABEL_35;
    if ( v9->NumberParameters == 3 && v9->params.magicNumber == 429065504 && !v9->params.pThrowInfo )
      sub_620E9AF9(v14);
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
  v11 = _GetRangeOfTrysToCheck((const struct _s_FuncInfo *)a5, a7, state, &v20, &v15);
  while ( v20 < v15 )
  {
    if ( v11->tryLow <= v10 && v10 <= v11->tryHigh )
    {
      ExceptionRecorda = v11->pHandlerArray;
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
    unknown_libname_3(v9, 1);
}

/* ===== ?FindHandlerForForeignException@@YAXPAUEHExceptionRecord@@PAUEHRegistrationNode@@PAU_CONTEXT@@PAXPBU_s_FuncInfo@@HH1@Z ===== */
/* 620EA23C..620EA2E6  170 B */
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
    v8 = _GetRangeOfTrysToCheck(a5, a7, a6, &v12, &v11);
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
/* 620EA2E6..620EA343  93 B */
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
/* 620EA343..620EA3E1  158 B */
void __cdecl __FrameUnwindToState(int a1, int a2, int a3, int a4)
{
  EXCEPTION_POINTERS *v4; // ecx
  int i; // esi
  int v6; // eax

  for ( i = *(_DWORD *)(a1 + 8); i != a4; i = *(_DWORD *)(*(_DWORD *)(a3 + 8) + 8 * i) )
  {
    if ( i <= -1 || i >= *(_DWORD *)(a3 + 4) )
      sub_620E9AF9(v4);
    v6 = *(_DWORD *)(*(_DWORD *)(a3 + 8) + 8 * i + 4);
    if ( v6 )
      _CallSettingFrame(v6, a1, 259);
  }
  *(_DWORD *)(a1 + 8) = i;
}

/* ===== unknown_libname_2 ===== */
/* 620EA3E1..620EA3F7  22 B */
// Microsoft VisualC 2-14/net runtime
int __cdecl unknown_libname_2(_DWORD **a1)
{
  if ( **a1 == -529697949 )
    terminate();
  return 0;
}

/* ===== ?CatchIt@@YAXPAUEHExceptionRecord@@PAUEHRegistrationNode@@PAU_CONTEXT@@PAXPBU_s_FuncInfo@@PBU_s_HandlerType@@PBU_s_CatchableType@@PBU_s_TryBlockMapEntry@@H1E@Z ===== */
/* 620EA3F7..620EA472  123 B */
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
/* 620EA472..620EA58D  283 B */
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
    unknown_libname_3(a1, v8);
  }
  return v9;
}

/* ===== ?ExFilterRethrow@@YAHPAU_EXCEPTION_POINTERS@@@Z ===== */
/* 620EA58D..620EA5B7  42 B */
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
/* 620EA5B7..620EA77B  452 B */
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
          sub_620E9AF9(v8);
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
              sub_620E90C0((int)v6, (int)a4->copyFunction);
            }
            else
            {
              AdjustPointer(a1->params.pExceptionObject, &a4->thisDisplacement);
              sub_620E90B9((int)v6, (int)a4->copyFunction);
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

/* ===== unknown_libname_3 ===== */
/* 620EA77B..620EA7E2  103 B */
// Microsoft VisualC 2-14/net runtime
int __cdecl unknown_libname_3(int a1)
{
  int result; // eax
  int v2; // ecx

  result = a1;
  if ( a1 )
  {
    v2 = *(_DWORD *)(*(_DWORD *)(a1 + 28) + 4);
    if ( v2 )
      return sub_620E90B2(*(_DWORD *)(a1 + 24), v2);
  }
  return result;
}

/* ===== ?AdjustPointer@@YAPAXPAXABUPMD@@@Z ===== */
/* 620EA7E2..620EA805  35 B */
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
/* 620EA810..620EA85C  76 B */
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
/* 620EA85C..620EA8B0  84 B */
int _mtinit()
{
  DWORD *v0; // eax
  DWORD *v1; // esi
  DWORD CurrentThreadId; // eax

  _mtinitlocks();
  dwTlsIndex = TlsAlloc();
  if ( dwTlsIndex == -1 )
    return 0;
  v0 = (DWORD *)sub_620EECF4(1, 116);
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
/* 620EA8B0..620EA8CE  30 B */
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
/* 620EA8CE..620EA8E1  19 B */
int __cdecl _initptd(int a1)
{
  int result; // eax

  result = a1;
  *(_DWORD *)(a1 + 80) = dword_620FDB80;
  *(_DWORD *)(a1 + 20) = 1;
  return result;
}

/* ===== __getptd ===== */
/* 620EA8E1..620EA948  103 B */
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
    v2 = (_DWORD *)sub_620EECF4(1, 116);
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
/* 620EA948..620EA9E8  160 B */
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
        sub_620E95AE(Value[9]);
      if ( Value[10] )
        sub_620E95AE(Value[10]);
      if ( Value[12] )
        sub_620E95AE(Value[12]);
      if ( Value[14] )
        sub_620E95AE(Value[14]);
      if ( Value[16] )
        sub_620E95AE(Value[16]);
      if ( Value[17] )
        sub_620E95AE(Value[17]);
      if ( Value[20] != dword_620FDB80 )
        sub_620E95AE(Value[20]);
      sub_620E95AE(Value);
    }
    return TlsSetValue(dwTlsIndex, 0);
  }
  return result;
}

/* ===== GetCurrentThreadId ===== */
/* 620EA9E8..620EA9EE  6 B */
// attributes: thunk
DWORD __stdcall GetCurrentThreadId()
{
  return __imp_GetCurrentThreadId();
}

/* ===== GetCurrentThread ===== */
/* 620EA9EE..620EA9F4  6 B */
// attributes: thunk
HANDLE __stdcall GetCurrentThread()
{
  return __imp_GetCurrentThread();
}

/* ===== __flsbuf ===== */
/* 620EA9F4..620EAB0C  280 B */
int __cdecl _flsbuf(int Ch, FILE *File)
{
  int *v2; // esi
  int flag; // eax
  int v4; // ebx
  int v5; // eax
  const void *v6; // eax
  signed int v7; // edi
  int *v8; // eax

  v2 = (int *)File;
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
    v2[3] = flag;
    return -1;
  }
  LOBYTE(flag) = flag & 0xFE;
  *v2 = v2[2];
  v2[3] = flag;
LABEL_6:
  v5 = v2[3];
  v2[1] = 0;
  File = 0;
  LOBYTE(v5) = v5 & 0xED | 2;
  v2[3] = v5;
  if ( (v5 & 0x10C) == 0 && (v2 != dword_620FDC28 && v2 != dword_620FDC48 || !_isatty(v4)) )
    _getbuf(v2);
  if ( (v2[3] & 0x108) != 0 )
  {
    v6 = (const void *)v2[2];
    v7 = *v2 - (_DWORD)v6;
    *v2 = (int)v6 + 1;
    v2[1] = v2[6] - 1;
    if ( v7 <= 0 )
    {
      if ( v4 == -1 )
        v8 = dword_620FD878;
      else
        v8 = (int *)(dword_621004E0[v4 >> 5] + 36 * (v4 & 0x1F));
      if ( (v8[1] & 0x20) != 0 )
        _lseek(v4, 0, 2);
    }
    else
    {
      File = (FILE *)_write(v4, v6, v7);
    }
    *(_BYTE *)v2[2] = Ch;
  }
  else
  {
    v7 = 1;
    File = (FILE *)_write(v4, &Ch, 1u);
  }
  if ( File == (FILE *)v7 )
    return (unsigned __int8)Ch;
  v2[3] |= 0x20u;
  return -1;
}

/* ===== __output ===== */
/* 620EAB0C..620EB22D  1825 B */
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
        v8 = off_620F756C[v4] & 0xF;
      v46 = byte_620F758C[8 * v8 + v3] >> 4;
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
                if ( *((char *)off_620FD93C + 2 * (unsigned __int8)v4 + 1) < 0 )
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
                p_MbCh = (int)Str;
                v20 = strlen(Str);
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
              off_620FB758[0]();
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
                  v13 = (char *)off_620FB788;
                  p_MbCh = (int)off_620FB788;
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
                  v13 = Str;
                  p_MbCh = (int)Str;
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
/* 620EB24D..620EB282  53 B */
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
/* 620EB282..620EB2B3  49 B */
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
/* 620EB2B3..620EB2EB  56 B */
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
/* 620EB2EB..620EB2F8  13 B */
int __cdecl get_int_arg(_DWORD *a1)
{
  *a1 += 4;
  return *(_DWORD *)(*a1 - 4);
}

/* ===== _get_int64_arg ===== */
/* 620EB2F8..620EB308  16 B */
__int64 __cdecl get_int64_arg(_DWORD *a1)
{
  *a1 += 8;
  return *(_QWORD *)(*a1 - 8);
}

/* ===== _get_short_arg ===== */
/* 620EB308..620EB316  14 B */
__int16 __cdecl get_short_arg(_DWORD *a1)
{
  *a1 += 4;
  return *(_WORD *)(*a1 - 4);
}

/* ===== __cinit ===== */
/* 620EB316..620EB343  45 B */
void _cinit()
{
  if ( off_620FB734 )
    off_620FB734();
  _initterm(&First, &Last);
  _initterm(&dword_620FB000, &dword_620FB008);
}

/* ===== _exit ===== */
/* 620EB343..620EB354  17 B */
void __cdecl __noreturn exit(int Code)
{
  doexit(Code, 0, 0);
}

/* ===== __exit ===== */
/* 620EB354..620EB365  17 B */
void __cdecl __noreturn _exit(int Code)
{
  doexit(Code, 1, 0);
}

/* ===== __cexit ===== */
/* 620EB365..620EB374  15 B */
void __cdecl _cexit()
{
  doexit(0, 0, 1);
}

/* ===== __c_exit ===== */
/* 620EB374..620EB383  15 B */
void __cdecl _c_exit()
{
  doexit(0, 1, 1);
}

/* ===== _doexit ===== */
/* 620EB383..620EB426  163 B */
int __cdecl doexit(UINT uExitCode, int a2, int a3)
{
  HANDLE CurrentProcess; // eax
  void (**v4)(void); // esi

  _lockexit();
  if ( dword_620FEF38 == 1 )
  {
    CurrentProcess = GetCurrentProcess();
    TerminateProcess(CurrentProcess, uExitCode);
  }
  dword_620FEF34 = 1;
  byte_620FEF30 = a3;
  if ( !a2 )
  {
    if ( dword_62100618 )
    {
      v4 = (void (**)(void))(dword_62100614 - 4);
      if ( dword_62100614 - 4 >= (unsigned int)dword_62100618 )
      {
        do
        {
          if ( *v4 )
            (*v4)();
          --v4;
        }
        while ( v4 >= dword_62100618 );
      }
    }
    _initterm(&dword_620FB024, &dword_620FB02C);
  }
  _initterm(&dword_620FB030, &dword_620FB038);
  if ( !a3 )
  {
    dword_620FEF38 = 1;
    ExitProcess(uExitCode);
  }
  return _unlockexit();
}

/* ===== __lockexit ===== */
/* 620EB428..620EB431  9 B */
int _lockexit()
{
  return _lock(13);
}

/* ===== __unlockexit ===== */
/* 620EB431..620EB43A  9 B */
int _unlockexit()
{
  return _unlock(13);
}

/* ===== __initterm ===== */
/* 620EB43A..620EB454  26 B */
void __cdecl _initterm(_PVFV *First, _PVFV *Last)
{
  while ( First < Last )
  {
    if ( *First )
      (*First)();
    ++First;
  }
}

/* ===== sub_620EB454 ===== */
/* 620EB454..620EB783  815 B */
void *__cdecl sub_620EB454(LPVOID lpMem, SIZE_T dwBytes)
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
    if ( dword_62100608 == 3 )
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
            if ( v4 <= dword_62100600 )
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
                  sub_620EBC30(v16, lpMem);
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
                sub_620EBC30(v16, lpMem);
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
        if ( v17 || !dword_620FEFA0 )
          break;
        if ( !_callnewh(v4) )
          return 0;
      }
    }
    else if ( dword_62100608 == 2 )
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
          v8 = (unsigned __int8 *)sub_620ECD82(v2, &v12, &v15);
          v9 = v8;
          v14 = v8;
          if ( v8 )
          {
            if ( v4 < dword_620FD7B4 )
            {
              if ( sub_620ED14A(v12, v15, v8, v4 >> 4) )
              {
                v17 = lpMem;
              }
              else
              {
                v17 = (void *)sub_620ECE1E(v4 >> 4);
                if ( v17 )
                {
                  v10 = 16 * *v9;
                  v13 = v10;
                  if ( v10 >= v4 )
                    v10 = v4;
                  memcpy_0(v17, lpMem, v10);
                  sub_620ECDD9(v12, v15, v9);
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
                sub_620ECDD9(v12, v15, v9);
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
        if ( v17 || !dword_620FEFA0 )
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
        if ( result || !dword_620FEFA0 )
          break;
        if ( !_callnewh(v4) )
          return 0;
      }
    }
  }
  else
  {
    sub_620E95AE(lpMem);
    return 0;
  }
  return result;
}

/* ===== sub_620EB783 ===== */
/* 620EB783..620EB871  238 B */
SIZE_T __cdecl sub_620EB783(_DWORD *lpMem)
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

  if ( dword_62100608 == 3 )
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
    if ( dword_62100608 != 2 )
      return HeapSize(hHeap, 0, lpMem);
    _lock(9);
    ms_exc.registration.TryLevel = 1;
    v3 = (unsigned __int8 *)sub_620ECD82(lpMem, v5, v7);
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

/* ===== sub_620EB871 ===== */
/* 620EB871..620EB89E  45 B */
char __cdecl sub_620EB871(int a1)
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

/* ===== sub_620EB89E ===== */
/* 620EB89E..620EB9E6  328 B */
int sub_620EB89E()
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
  struct _OSVERSIONINFOA VersionInformation; // [esp+1198h] [ebp-98h] BYREF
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
    sub_620EB871((int)v12);
    return 3 - (v12[0] < 6u);
  }
  return result;
}

/* ===== sub_620EB9E6 ===== */
/* 620EB9E6..620EBA43  93 B */
int __cdecl sub_620EB9E6(int a1)
{
  int v1; // eax
  int v2; // eax

  hHeap = HeapCreate(a1 == 0, 0x1000u, 0);
  if ( !hHeap )
    return 0;
  v1 = sub_620EB89E();
  dword_62100608 = v1;
  if ( v1 == 3 )
  {
    v2 = __sbh_heap_init(1016);
  }
  else
  {
    if ( v1 != 2 )
      return 1;
    v2 = sub_620ECB26();
  }
  if ( !v2 )
  {
    HeapDestroy(hHeap);
    return 0;
  }
  return 1;
}

/* ===== sub_620EBA43 ===== */
/* 620EBA43..620EBAEB  168 B */
BOOL sub_620EBA43()
{
  int v0; // ebx
  LPVOID *v1; // esi
  _UNKNOWN **v2; // esi
  void *v3; // eax

  if ( dword_62100608 == 3 )
  {
    v0 = 0;
    if ( dword_621005F8 > 0 )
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
      while ( v0 < dword_621005F8 );
    }
    HeapFree(hHeap, 0, lp);
  }
  else if ( dword_62100608 == 2 )
  {
    v2 = &off_620FB790;
    do
    {
      v3 = v2[4];
      if ( v3 )
        VirtualFree(v3, 0, 0x8000u);
      v2 = (_UNKNOWN **)*v2;
    }
    while ( v2 != &off_620FB790 );
  }
  return HeapDestroy(hHeap);
}

/* ===== ___sbh_heap_init ===== */
/* 620EBBBD..620EBC05  72 B */
int __cdecl __sbh_heap_init(int a1)
{
  int result; // eax

  result = (int)HeapAlloc(hHeap, 0, 0x140u);
  lp = (LPVOID)result;
  if ( result )
  {
    dword_621005F4 = 0;
    dword_621005F8 = 0;
    dword_621005EC = result;
    dword_62100600 = a1;
    dword_621005E4 = 16;
    return 1;
  }
  return result;
}

/* ===== ___sbh_find_block ===== */
/* 620EBC05..620EBC30  43 B */
char *__cdecl __sbh_find_block(int a1)
{
  char *result; // eax

  for ( result = (char *)lp; result < (char *)lp + 20 * dword_621005F8; result += 20 )
  {
    if ( (unsigned int)(a1 - *((_DWORD *)result + 3)) < 0x100000 )
      return result;
  }
  return 0;
}

/* ===== sub_620EBC30 ===== */
/* 620EBC30..620EBF59  809 B */
_DWORD *__cdecl sub_620EBC30(_DWORD *a1, int a2)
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
      if ( dword_621005F4 )
      {
        VirtualFree((LPVOID)(*((_DWORD *)dword_621005F4 + 3) + (dword_621005E8 << 15)), 0x8000u, 0x4000u);
        *((_DWORD *)dword_621005F4 + 2) |= 0x80000000 >> dword_621005E8;
        *(_DWORD *)(*((_DWORD *)dword_621005F4 + 4) + 4 * dword_621005E8 + 196) = 0;
        --*(_BYTE *)(*((_DWORD *)dword_621005F4 + 4) + 67);
        v18 = (LPVOID *)dword_621005F4;
        if ( !*(_BYTE *)(*((_DWORD *)dword_621005F4 + 4) + 67) )
        {
          *((_DWORD *)dword_621005F4 + 1) &= ~1u;
          v18 = (LPVOID *)dword_621005F4;
        }
        if ( v18[2] == (LPVOID)-1 )
        {
          VirtualFree(v18[3], 0, 0x8000u);
          HeapFree(hHeap, 0, *((LPVOID *)dword_621005F4 + 4));
          memcpy(
            dword_621005F4,
            (char *)dword_621005F4 + 20,
            (size_t)lp + 20 * dword_621005F8 - (_DWORD)dword_621005F4 - 20);
          --dword_621005F8;
          if ( a1 > dword_621005F4 )
            a1 -= 5;
          dword_621005EC = (int)lp;
        }
      }
      result = a1;
      dword_621005E8 = v4;
      dword_621005F4 = a1;
    }
  }
  return result;
}

/* ===== ___sbh_alloc_block ===== */
/* 620EBF59..620EC262  777 B */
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

  v32 = (char *)lp + 20 * dword_621005F8;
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
  i = (char *)dword_621005EC;
  v34 = (char *)dword_621005EC;
  if ( dword_621005EC < (unsigned int)lp + 20 * dword_621005F8 )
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
      v4 = i == (char *)dword_621005EC;
      v34 = i;
      if ( (unsigned int)i >= dword_621005EC )
        break;
      if ( v2 & *(_DWORD *)i | v30 & *((_DWORD *)i + 1) )
      {
        v4 = i == (char *)dword_621005EC;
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
          v6 = i == (char *)dword_621005EC;
          v34 = i;
          if ( (unsigned int)i >= dword_621005EC )
            break;
          if ( *((_DWORD *)i + 2) )
          {
            v6 = i == (char *)dword_621005EC;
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
  dword_621005EC = (int)i;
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
  if ( v4 && i == dword_621005F4 && v33 == dword_621005E8 )
    dword_621005F4 = 0;
  *v8 = v33;
  return v24 + 1;
}

/* ===== ___sbh_alloc_new_region ===== */
/* 620EC262..620EC313  177 B */
char *__sbh_alloc_new_region()
{
  int v0; // eax
  void *v1; // eax
  char *v2; // esi
  LPVOID v3; // eax
  LPVOID v4; // eax

  v0 = dword_621005F8;
  if ( dword_621005F8 == dword_621005E4 )
  {
    v1 = HeapReAlloc(hHeap, 0, lp, 4 * (5 * dword_621005E4 + 80));
    if ( !v1 )
      return 0;
    dword_621005E4 += 16;
    lp = v1;
    v0 = dword_621005F8;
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
  ++dword_621005F8;
  **((_DWORD **)v2 + 4) = -1;
  return v2;
}

/* ===== ___sbh_alloc_new_group ===== */
/* 620EC313..620EC40E  251 B */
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
/* 620EC40E..620EC704  758 B */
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
/* 620EC7D5..620ECB04  815 B */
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

  if ( IsBadWritePtr(::lp, 20 * dword_621005F8) )
    return -1;
  v1 = ::lp;
  v22 = ::lp;
  v28 = 0;
  if ( dword_621005F8 <= 0 )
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
      if ( v28 < dword_621005F8 )
        continue;
      return 0;
    }
    break;
  }
  return -2;
}

/* ===== sub_620ECB04 ===== */
/* 620ECB04..620ECB0A  6 B */
int sub_620ECB04()
{
  return dword_620FD7B4;
}

/* ===== sub_620ECB26 ===== */
/* 620ECB26..620ECC6A  324 B */
int *sub_620ECB26()
{
  int *v0; // esi
  _DWORD *v1; // eax
  _DWORD *v2; // edi
  int *v3; // eax
  int v4; // ebp
  int v5; // edx

  if ( dword_620FB7A0 == -1 )
  {
    v0 = (int *)&off_620FB790;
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
    if ( v0 != (int *)&off_620FB790 )
      HeapFree(hHeap, 0, v0);
    return 0;
  }
  if ( !VirtualAlloc(v1, 0x10000u, 0x1000u, 4u) )
  {
    VirtualFree(v2, 0, 0x8000u);
    goto LABEL_19;
  }
  if ( v0 == (int *)&off_620FB790 )
  {
    if ( !off_620FB790 )
      off_620FB790 = &off_620FB790;
    if ( !lpMem )
      lpMem = &off_620FB790;
  }
  else
  {
    *v0 = (int)&off_620FB790;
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

/* ===== sub_620ECC6A ===== */
/* 620ECC6A..620ECCC0  86 B */
_UNKNOWN **__cdecl sub_620ECC6A(LPVOID *lpMem)
{
  _UNKNOWN **result; // eax

  result = (_UNKNOWN **)VirtualFree(lpMem[4], 0, 0x8000u);
  if ( off_620FD7B0 == (_UNKNOWN **)lpMem )
  {
    result = (_UNKNOWN **)lpMem[1];
    off_620FD7B0 = result;
  }
  if ( lpMem == (LPVOID *)&off_620FB790 )
  {
    dword_620FB7A0 = -1;
  }
  else
  {
    *(_DWORD *)lpMem[1] = *lpMem;
    *((_DWORD *)*lpMem + 1) = lpMem[1];
    return (_UNKNOWN **)HeapFree(hHeap, 0, lpMem);
  }
  return result;
}

/* ===== sub_620ECCC0 ===== */
/* 620ECCC0..620ECD82  194 B */
void __cdecl sub_620ECCC0(int a1)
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
          --dword_620FEF3C;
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
          sub_620ECC6A((LPVOID *)v5);
      }
    }
  }
  while ( v1 != lpMem && a1 > 0 );
}

/* ===== sub_620ECD82 ===== */
/* 620ECD82..620ECDD9  87 B */
unsigned int __cdecl sub_620ECD82(unsigned int a1, _DWORD *a2, unsigned int *a3)
{
  _UNKNOWN **v3; // ecx

  v3 = &off_620FB790;
  while ( a1 <= (unsigned int)v3[4] || a1 >= (unsigned int)v3[5] )
  {
    v3 = (_UNKNOWN **)*v3;
    if ( v3 == &off_620FB790 )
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

/* ===== sub_620ECDD9 ===== */
/* 620ECDD9..620ECE1E  69 B */
void __cdecl sub_620ECDD9(int a1, int a2, _BYTE *a3)
{
  _DWORD *v3; // eax
  bool v4; // zf

  v3 = (_DWORD *)(a1 + 8 * ((a2 - *(_DWORD *)(a1 + 16)) >> 12) + 24);
  *v3 += (unsigned __int8)*a3;
  *a3 = 0;
  v4 = *v3 == 240;
  v3[1] = 241;
  if ( v4 && ++dword_620FEF3C == 32 )
    sub_620ECCC0(16);
}

/* ===== sub_620ECE1E ===== */
/* 620ECE1E..620ED026  520 B */
_DWORD *__cdecl sub_620ECE1E(unsigned int a1)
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

  v1 = (char *)off_620FD7B0;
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
            result = (_DWORD *)sub_620ED026(v4, *(_DWORD *)v3, a1);
            if ( result )
            {
LABEL_21:
              off_620FD7B0 = (_UNKNOWN **)v1;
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
            result = (_DWORD *)sub_620ED026(v19, *(_DWORD *)v3, v5);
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
  while ( v1 != (char *)off_620FD7B0 );
  v7 = (char *)&off_620FB790;
  while ( *((_DWORD *)v7 + 4) == -1 || !*((_DWORD *)v7 + 3) )
  {
    v7 = *(char **)v7;
    if ( v7 == (char *)&off_620FB790 )
    {
      v15 = sub_620ECB26();
      if ( v15 )
      {
        v16 = v15[4];
        *(_BYTE *)(v16 + 8) = v5;
        off_620FD7B0 = (_UNKNOWN **)v15;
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
  off_620FD7B0 = (_UNKNOWN **)v7;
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

/* ===== sub_620ED026 ===== */
/* 620ED026..620ED14A  292 B */
int __cdecl sub_620ED026(int a1, unsigned int a2, unsigned int a3)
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

/* ===== sub_620ED14A ===== */
/* 620ED14A..620ED1F3  169 B */
int __cdecl sub_620ED14A(int a1, _DWORD *a2, _BYTE *a3, unsigned int a4)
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
/* 620ED351..620ED37A  41 B */
void _mtinitlocks()
{
  InitializeCriticalSection(lpCriticalSection);
  InitializeCriticalSection(off_620FD7EC);
  InitializeCriticalSection(off_620FD7DC);
  InitializeCriticalSection(off_620FD7BC);
}

/* ===== __mtdeletelocks ===== */
/* 620ED37A..620ED3E6  108 B */
void _mtdeletelocks()
{
  LPCRITICAL_SECTION *v0; // esi

  v0 = &dword_620FD7B8;
  do
  {
    if ( *v0 && v0 != &lpCriticalSection && v0 != &off_620FD7EC && v0 != &off_620FD7DC && v0 != &off_620FD7BC )
    {
      DeleteCriticalSection(*v0);
      sub_620E95AE(*v0);
    }
    ++v0;
  }
  while ( (int)v0 < (int)dword_620FD878 );
  DeleteCriticalSection(off_620FD7DC);
  DeleteCriticalSection(off_620FD7EC);
  DeleteCriticalSection(lpCriticalSection);
  DeleteCriticalSection(off_620FD7BC);
}

/* ===== __lock ===== */
/* 620ED3E6..620ED447  97 B */
void __cdecl _lock(int a1)
{
  LPCRITICAL_SECTION *v1; // esi
  struct _RTL_CRITICAL_SECTION *v2; // edi

  v1 = &dword_620FD7B8 + a1;
  if ( !*v1 )
  {
    v2 = (struct _RTL_CRITICAL_SECTION *)malloc(0x18u);
    if ( !v2 )
      _amsg_exit(0x11u);
    _lock(17);
    if ( *v1 )
    {
      sub_620E95AE(v2);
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
/* 620ED447..620ED45C  21 B */
void __cdecl _unlock(int a1)
{
  LeaveCriticalSection(*(&dword_620FD7B8 + a1));
}

/* ===== nullsub_4 ===== */
/* 620ED473..620ED474  1 B */
void nullsub_4()
{
  ;
}

/* ===== ?_set_new_handler@@YAP6AHI@ZP6AHI@Z@Z ===== */
/* 620ED474..620ED498  36 B */
int (__cdecl *__cdecl _set_new_handler(int (__cdecl *a1)(unsigned int)))(unsigned int)
{
  int v1; // esi

  _lock(9);
  v1 = dword_620FEFA4;
  dword_620FEFA4 = (int)a1;
  _unlock(9);
  return (int (__cdecl *)(unsigned int))v1;
}

/* ===== sub_620ED498 ===== */
/* 620ED498..620ED49E  6 B */
int sub_620ED498()
{
  return dword_620FEFA4;
}

/* ===== __callnewh ===== */
/* 620ED49E..620ED4B9  27 B */
int __cdecl _callnewh(size_t Size)
{
  return dword_620FEFA4 && dword_620FEFA4(Size);
}

/* ===== __ioinit ===== */
/* 620ED4B9..620ED675  444 B */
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
  dword_621004E0[0] = (int)v0;
  uNumber = 32;
  for ( i = (unsigned int)(v0 + 1152); (unsigned int)v1 < i; i = dword_621004E0[0] + 1152 )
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
      v5 = dword_621004E4;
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
        v9 = dword_621004E0[k >> 5] + 36 * (k & 0x1F);
        *(_DWORD *)v9 = *v18;
        *(_BYTE *)(v9 + 4) = *v4;
      }
      ++v18;
      ++k;
    }
  }
  for ( m = 0; m < 3; ++m )
  {
    v11 = dword_621004E0[0] + 36 * m;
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
/* 620ED675..620ED6C9  84 B */
void _ioterm()
{
  LPVOID *v0; // esi
  char *v1; // edi
  struct _RTL_CRITICAL_SECTION *v2; // ebx

  v0 = (LPVOID *)dword_621004E0;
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
      sub_620E95AE(*v0);
      *v0 = 0;
    }
    ++v0;
  }
  while ( (int)v0 < (int)&uNumber );
}

/* ===== __setenvp ===== */
/* 620ED6C9..620ED782  185 B */
void _setenvp()
{
  char *v0; // esi
  int v1; // edi
  char **v2; // esi
  const char *i; // edi
  size_t v4; // eax
  size_t v5; // ebp
  char *v6; // eax

  if ( !dword_62100610 )
    __initmbctable();
  v0 = dword_620FEEE8;
  v1 = 0;
  while ( *v0 )
  {
    if ( *v0 != 61 )
      ++v1;
    v0 += strlen(v0) + 1;
  }
  v2 = (char **)malloc(4 * v1 + 4);
  dword_620FEF18 = v2;
  if ( !v2 )
    _amsg_exit(9u);
  for ( i = dword_620FEEE8; *i; i += v5 )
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
  sub_620E95AE(dword_620FEEE8);
  dword_620FEEE8 = 0;
  *v2 = 0;
  dword_6210060C = 1;
}

/* ===== __setargv ===== */
/* 620ED782..620ED81B  153 B */
int _setargv()
{
  CHAR *v0; // edi
  char *v1; // esi
  int result; // eax
  int v3; // [esp+Ch] [ebp-8h] BYREF
  int v4; // [esp+10h] [ebp-4h] BYREF

  if ( !dword_62100610 )
    __initmbctable();
  GetModuleFileNameA(0, Filename, 0x104u);
  dword_620FEF28 = (int)Filename;
  v0 = Filename;
  if ( *(_BYTE *)dword_6210061C )
    v0 = (CHAR *)dword_6210061C;
  parse_cmdline(v0, 0, 0, &v4, &v3);
  v1 = (char *)malloc(v3 + 4 * v4);
  if ( !v1 )
    _amsg_exit(8u);
  parse_cmdline(v0, v1, &v1[4 * v4], &v4, &v3);
  result = v4 - 1;
  dword_620FEF10 = (int)v1;
  dword_620FEF0C = v4 - 1;
  return result;
}

/* ===== _parse_cmdline ===== */
/* 620ED81B..620ED9CF  436 B */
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
      if ( (byte_620FF3A1[v9] & 4) != 0 )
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
      if ( (byte_620FF3A1[v10] & 4) != 0 )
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
          if ( (byte_620FF3A1[v15] & 4) != 0 )
          {
            *v6++ = v15;
            ++v8;
            ++*a5;
          }
          *v6++ = *v8;
        }
        else if ( (byte_620FF3A1[v15] & 4) != 0 )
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
/* 620ED9CF..620EDB01  306 B */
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
  if ( dword_620FF0AC )
  {
    if ( dword_620FF0AC == 1 )
      goto LABEL_7;
    if ( dword_620FF0AC != 2 )
      return 0;
  }
  else
  {
    EnvironmentStringsW = GetEnvironmentStringsW();
    if ( EnvironmentStringsW )
    {
      dword_620FF0AC = 1;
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
              sub_620E95AE(lpMem);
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
    dword_620FF0AC = 2;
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
/* 620EDB01..620EDB3A  57 B */
int _FF_MSGBANNER()
{
  int result; // eax

  result = dword_620FEEF0;
  if ( dword_620FEEF0 == 1 || !dword_620FEEF0 && dword_620FEEF4 == 1 )
  {
    _NMSG_WRITE(0xFCu);
    if ( dword_620FF0B0 )
      dword_620FF0B0();
    return _NMSG_WRITE(0xFFu);
  }
  return result;
}

/* ===== __NMSG_WRITE ===== */
/* 620EDB3A..620EDC8D  339 B */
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
  result = dword_620FD8A0;
  do
  {
    if ( NumberOfBytesWritten == *result )
      break;
    result += 2;
    ++v1;
  }
  while ( (int)result < (int)&cbMultiByte );
  v3 = 2 * v1;
  if ( NumberOfBytesWritten == dword_620FD8A0[2 * v1] )
  {
    result = (int *)dword_620FEEF0;
    if ( dword_620FEEF0 == 1 || !dword_620FEEF0 && dword_620FEEF4 == 1 )
    {
      v5 = (const char **)&(&off_620FD8A4)[v3];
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
      strcat(Destination, (&off_620FD8A4)[v3]);
      return (int *)__crtMessageBoxA(Destination, "Microsoft Visual C++ Runtime Library", 73744);
    }
  }
  return result;
}

/* ===== _abort ===== */
/* 620EDCBE..620EDCD5  23 B */
void __cdecl __noreturn abort()
{
  _NMSG_WRITE(0xAu);
  raise(22);
  _exit(3);
}

/* ===== __statusfp ===== */
/* 620EDCD5..620EDCE8  19 B */
unsigned int __cdecl _statusfp()
{
  return _abstract_sw();
}

/* ===== __clearfp ===== */
/* 620EDCE8..620EDCFC  20 B */
unsigned int __cdecl _clearfp()
{
  __asm { fnclex; Clear Exceptions (no wait) }
  return _abstract_sw();
}

/* ===== __control87 ===== */
/* 620EDCFC..620EDD31  53 B */
unsigned int __cdecl _control87(unsigned int NewValue, unsigned int Mask)
{
  unsigned int v2; // esi

  v2 = Mask & NewValue | ~Mask & _abstract_cw();
  _hw_cw(v2);
  return v2;
}

/* ===== __controlfp ===== */
/* 620EDD31..620EDD47  22 B */
unsigned int __cdecl _controlfp(unsigned int NewValue, unsigned int Mask)
{
  return _control87(NewValue, Mask & 0xFFF7FFFF);
}

/* ===== __fpreset ===== */
/* 620EDD47..620EDD72  43 B */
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
/* 620EDD72..620EDE04  146 B */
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
/* 620EDE04..620EDE8D  137 B */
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
/* 620EDE8D..620EDEC2  53 B */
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
/* 620EDEC2..620EDF37  117 B */
int __cdecl _isctype(int C, int Type)
{
  int v2; // ecx
  int v3; // eax
  int result; // eax
  int SrcStr; // [esp+0h] [ebp-4h] BYREF

  SrcStr = v2;
  if ( (unsigned int)(C + 1) <= 0x100 )
  {
    v3 = *((unsigned __int16 *)off_620FD93C + C);
    return Type & v3;
  }
  if ( *((char *)off_620FD93C + 2 * BYTE1(C) + 1) >= 0 )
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
/* 620EDF37..620EDF3F  8 B */
int __cdecl _tolower(int C)
{
  return C + 32;
}

/* ===== _tolower ===== */
/* 620EDF3F..620EDFAE  111 B */
int __cdecl tolower(int C)
{
  int v1; // ebx
  int result; // eax
  int Ca; // [esp+8h] [ebp+4h]

  v1 = 0;
  if ( dword_620FF0F8 )
  {
    InterlockedIncrement(&Addend);
    if ( dword_620FF274 )
    {
      InterlockedDecrement(&Addend);
      _lock(19);
      v1 = 1;
    }
    Ca = tolower_0(C);
    if ( v1 )
      _unlock(19);
    else
      InterlockedDecrement(&Addend);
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
/* 620EDFAE..620EE079  203 B */
int __cdecl tolower_0(int C)
{
  int result; // eax
  int v2; // ebx
  int v3; // eax
  int v4; // eax
  int v5; // eax
  CHAR DestStr[4]; // [esp+Ch] [ebp-4h] BYREF

  if ( dword_620FF0F8 )
  {
    v2 = C;
    if ( (C >= 256 || (cbMultiByte <= 1 ? (v3 = *((_BYTE *)off_620FD93C + 2 * C) & 1) : (v3 = _isctype(C, 1)), v3))
      && (*((char *)off_620FD93C + 2 * BYTE1(v2) + 1) >= 0
        ? (LOWORD(C) = (unsigned __int8)v2, v4 = 1)
        : (LOBYTE(C) = BYTE1(v2), *(_WORD *)((char *)&C + 1) = (unsigned __int8)v2, v4 = 2),
          (v5 = __crtLCMapStringA(dword_620FF0F8, 0x100u, (LPCSTR)&C, v4, DestStr, 3, 0, 1)) != 0) )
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
/* 620EE079..620EE0C2  73 B */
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
/* 620EE0C2..620EE118  86 B */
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
/* 620EE118..620EE1A4  140 B */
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
/* 620EE1A4..620EE1BF  27 B */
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
/* 620EE1BF..620EE1CB  12 B */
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
/* 620EE1CB..620EE1E6  27 B */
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
/* 620EE1E6..620EE273  141 B */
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
/* 620EE273..620EE3DF  364 B */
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

/* ===== sub_620EE3DF ===== */
/* 620EE3DF..620EE3F5  22 B */
int __cdecl sub_620EE3DF(unsigned __int16 *a1, unsigned int *a2)
{
  return _ld12cvt(a1, a2, dword_620FDB48);
}

/* ===== sub_620EE3F5 ===== */
/* 620EE3F5..620EE40B  22 B */
int __cdecl sub_620EE3F5(unsigned __int16 *a1, unsigned int *a2)
{
  return _ld12cvt(a1, a2, dword_620FDB60);
}

/* ===== __ld12told ===== */
/* 620EE40B..620EE485  122 B */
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

/* ===== sub_620EE485 ===== */
/* 620EE485..620EE4B2  45 B */
int __cdecl sub_620EE485(unsigned int *a1, int a2)
{
  unsigned __int16 v3[6]; // [esp+0h] [ebp-Ch] BYREF

  __strgtold12(v3, &a2, a2, 0, 0, 0, 0);
  return sub_620EE3DF(v3, a1);
}

/* ===== __atoldbl ===== */
/* 620EE4B2..620EE4E0  46 B */
int __cdecl _atoldbl(_LDOUBLE *Result, char *String)
{
  unsigned __int16 v3[6]; // [esp+0h] [ebp-Ch] BYREF

  __strgtold12(v3, &String, String, 1, 0, 0, 0);
  return _ld12told(v3, (int)Result);
}

/* ===== sub_620EE4E0 ===== */
/* 620EE4E0..620EE50D  45 B */
int __cdecl sub_620EE4E0(unsigned int *a1, int a2)
{
  unsigned __int16 v3[6]; // [esp+0h] [ebp-Ch] BYREF

  __strgtold12(v3, &a2, a2, 0, 0, 0, 0);
  return sub_620EE3F5(v3, a1);
}

/* ===== __fptostr ===== */
/* 620EE50D..620EE584  119 B */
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
/* 620EE584..620EE5E0  92 B */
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
/* 620EE5E0..620EE696  182 B */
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

/* ===== _strcpy ===== */
/* 620EE6A0..620EE6A7  7 B */
char *__cdecl strcpy(char *Destination, const char *Source)
{
  JUMPOUT(0x620EE711);
}

/* ===== _strcat ===== */
/* 620EE6B0..620EE790  224 B */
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
            goto _byte_0;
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
_byte_0:
  *v6 = v8;
  return Destination;
}

/* ===== _memset ===== */
/* 620EE790..620EE7E8  88 B */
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

/* ===== _memcpy ===== */
/* 620EE7F0..620EEB25  821 B */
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
        __asm { jmp     dword ptr ds:(loc_620EE9D4+4)[eax*4]; Indirect Near Jump }
        return result;
    }
  }
  else
  {
    if ( ((unsigned __int8)a1 & 3) != 0 )
    {
      if ( Size >= 4 )
        __asm { jmp     dword ptr ds:(loc_620EE84C+4)[eax*4]; Indirect Near Jump }
      __asm { jmp     dword ptr ds:TrailUp0[ecx*4]; jumptable 620EE825 case 0 }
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

/* ===== _strlen ===== */
/* 620EEB30..620EEBAB  123 B */
size_t __cdecl strlen(const char *Str)
{
  const char *v1; // ecx
  int v3; // eax
  int v4; // eax

  v1 = Str;
  if ( ((unsigned __int8)Str & 3) == 0 )
    goto main_loop_0;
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
main_loop_0:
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

/* ===== __fptrap ===== */
/* 620EEBAB..620EEBB2  7 B */
void __noreturn _fptrap()
{
  _amsg_exit(2u);
}

/* ===== ?__CxxUnhandledExceptionFilter@@YGJPAU_EXCEPTION_POINTERS@@@Z ===== */
/* 620EEBB4..620EEBFA  70 B */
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

/* ===== sub_620EEBFA ===== */
/* 620EEBFA..620EEC0B  17 B */
LONG (__stdcall *sub_620EEBFA())(struct _EXCEPTION_POINTERS *ExceptionInfo)
{
  LONG (__stdcall *result)(struct _EXCEPTION_POINTERS *); // eax

  result = SetUnhandledExceptionFilter(__CxxUnhandledExceptionFilter);
  lpfn = result;
  return result;
}

/* ===== sub_620EEC0B ===== */
/* 620EEC0B..620EEC18  13 B */
LPTOP_LEVEL_EXCEPTION_FILTER sub_620EEC0B()
{
  return SetUnhandledExceptionFilter(lpfn);
}

/* ===== ?_ValidateRead@@YAHPBXI@Z ===== */
/* 620EEC18..620EEC34  28 B */
BOOL __cdecl _ValidateRead(void *lp, UINT_PTR ucb)
{
  return !IsBadReadPtr(lp, ucb);
}

/* ===== ?_ValidateWrite@@YAHPAXI@Z ===== */
/* 620EEC34..620EEC50  28 B */
BOOL __cdecl _ValidateWrite(void *lp, UINT_PTR ucb)
{
  return !IsBadWritePtr(lp, ucb);
}

/* ===== ?_ValidateExecute@@YAHP6GHXZ@Z ===== */
/* 620EEC50..620EEC68  24 B */
BOOL __cdecl _ValidateExecute(FARPROC lpfn)
{
  return !IsBadCodePtr(lpfn);
}

/* ===== _strcmp ===== */
/* 620EEC70..620EECF4  132 B */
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

/* ===== sub_620EECF4 ===== */
/* 620EECF4..620EEE31  317 B */
int __cdecl sub_620EECF4(int a1, int a2)
{
  SIZE_T v2; // esi
  int result; // eax
  void *v4; // [esp+14h] [ebp-20h]
  unsigned int v5; // [esp+18h] [ebp-1Ch]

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
      if ( dword_62100608 == 3 )
      {
        if ( v5 > dword_62100600 )
          goto LABEL_14;
        _lock(9);
        v4 = __sbh_alloc_block(v5);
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
      if ( dword_62100608 == 2 && v2 <= dword_620FD7B4 )
      {
        _lock(9);
        v4 = sub_620ECE1E(v2 >> 4);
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
    if ( v4 || !dword_620FEFA0 )
      return (int)v4;
    result = _callnewh(v2);
    if ( !result )
      return result;
  }
}

/* ===== __XcptFilter ===== */
/* 620EEE31..620EEF6F  318 B */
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
        v7 = dword_620FDBF8;
        if ( dword_620FDBF8 < dword_620FDBF8 + dword_620FDBFC )
        {
          v8 = 12 * dword_620FDBF8;
          do
          {
            v8 += 12;
            *(_DWORD *)(v8 + v2[20] - 4) = 0;
            ++v7;
          }
          while ( v7 < dword_620FDBF8 + dword_620FDBFC );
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
/* 620EEF6F..620EEFA9  58 B */
_DWORD *__cdecl xcptlookup(int a1, _DWORD *a2)
{
  _DWORD *result; // eax

  result = a2;
  if ( *a2 != a1 )
  {
    do
      result += 3;
    while ( result < &a2[3 * dword_620FDC04] && *result != a1 );
  }
  if ( result >= &a2[3 * dword_620FDC04] || *result != a1 )
    return 0;
  return result;
}

/* ===== __lseek ===== */
/* 620EEFA9..620EF00E  101 B */
int __cdecl _lseek(int FileHandle, int Offset, int Origin)
{
  int v3; // edi

  if ( FileHandle < uNumber && (*(_BYTE *)(dword_621004E0[FileHandle >> 5] + 36 * (FileHandle & 0x1F) + 4) & 1) != 0 )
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
/* 620EF00E..620EF081  115 B */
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
  *(_BYTE *)(dword_621004E0[FileHandle >> 5] + 36 * (FileHandle & 0x1F) + 4) &= ~2u;
  return v4;
}

/* ===== __write ===== */
/* 620EF081..620EF0E6  101 B */
int __cdecl _write(int FileHandle, const void *Buf, unsigned int MaxCharCount)
{
  int v3; // edi

  if ( FileHandle < uNumber && (*(_BYTE *)(dword_621004E0[FileHandle >> 5] + 36 * (FileHandle & 0x1F) + 4) & 1) != 0 )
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
/* 620EF0E6..620EF271  395 B */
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
  v4 = &dword_621004E0[FileHandle >> 5];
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

/* ===== __getbuf ===== */
/* 620EF271..620EF2B5  68 B */
int __cdecl _getbuf(_DWORD *a1)
{
  void *v1; // eax
  int result; // eax

  ++dword_620FF0B8;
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
/* 620EF2B5..620EF2DE  41 B */
int __cdecl _isatty(int FileHandle)
{
  if ( FileHandle < uNumber )
    return *(_BYTE *)(dword_621004E0[FileHandle >> 5] + 36 * (FileHandle & 0x1F) + 4) & 0x40;
  else
    return 0;
}

/* ===== ___initstdio ===== */
/* 620EF2DE..620EF386  168 B */
int __initstdio()
{
  int v0; // eax
  int v1; // ecx
  int (**v2)[1024]; // eax
  int v3; // ecx
  int *v4; // edx
  int result; // eax

  v0 = dword_621004C0;
  if ( !dword_621004C0 )
  {
    v0 = 512;
LABEL_5:
    dword_621004C0 = v0;
    goto LABEL_6;
  }
  if ( dword_621004C0 < 20 )
  {
    v0 = 20;
    goto LABEL_5;
  }
LABEL_6:
  dword_620FF4A8 = sub_620EECF4(v0, 4);
  if ( !dword_620FF4A8 )
  {
    dword_621004C0 = 20;
    dword_620FF4A8 = sub_620EECF4(20, 4);
    if ( !dword_620FF4A8 )
      _amsg_exit(0x1Au);
  }
  v1 = 0;
  v2 = &off_620FDC08;
  do
  {
    *(_DWORD *)(v1 + dword_620FF4A8) = v2;
    v2 += 8;
    v1 += 4;
  }
  while ( (int)v2 < (int)dword_620FDE88 );
  v3 = 0;
  v4 = dword_620FDC18;
  do
  {
    result = *(_DWORD *)(dword_621004E0[v3 >> 5] + 36 * (v3 & 0x1F));
    if ( result == -1 || !result )
      *v4 = -1;
    v4 += 8;
    ++v3;
  }
  while ( (int)v4 < (int)dword_620FDC78 );
  return result;
}

/* ===== ___endstdio ===== */
/* 620EF386..620EF39A  20 B */
int __endstdio()
{
  int result; // eax

  result = sub_620F1EFC();
  if ( byte_620FEF30 )
    return _fcloseall();
  return result;
}

/* ===== __lock_file ===== */
/* 620EF39A..620EF3C9  47 B */
void __cdecl _lock_file(FILE *Stream)
{
  if ( Stream < (FILE *)&off_620FDC08 || Stream > (FILE *)dword_620FDE68 )
    EnterCriticalSection((LPCRITICAL_SECTION)&Stream[1]);
  else
    _lock((((char *)Stream - (char *)&off_620FDC08) >> 5) + 28);
}

/* ===== __lock_file2 ===== */
/* 620EF3C9..620EF3EC  35 B */
void __cdecl _lock_file2(int a1, int a2)
{
  if ( a1 >= 20 )
    EnterCriticalSection((LPCRITICAL_SECTION)(a2 + 32));
  else
    _lock(a1 + 28);
}

/* ===== __unlock_file ===== */
/* 620EF3EC..620EF41B  47 B */
void __cdecl _unlock_file(FILE *Stream)
{
  if ( Stream < (FILE *)&off_620FDC08 || Stream > (FILE *)dword_620FDE68 )
    LeaveCriticalSection((LPCRITICAL_SECTION)&Stream[1]);
  else
    _unlock((((char *)Stream - (char *)&off_620FDC08) >> 5) + 28);
}

/* ===== __unlock_file2 ===== */
/* 620EF41B..620EF43E  35 B */
void __cdecl _unlock_file2(int a1, int a2)
{
  if ( a1 >= 20 )
    LeaveCriticalSection((LPCRITICAL_SECTION)(a2 + 32));
  else
    _unlock(a1 + 28);
}

/* ===== _wctomb ===== */
/* 620EF43E..620EF497  89 B */
int __cdecl wctomb(char *MbCh, wchar_t WCh)
{
  int v2; // ebx
  int WCha; // [esp+18h] [ebp+Ch]

  InterlockedIncrement(&Addend);
  v2 = 0;
  if ( dword_620FF274 )
  {
    InterlockedDecrement(&Addend);
    _lock(19);
    v2 = 1;
  }
  WCha = _wctomb_lk(MbCh, WCh);
  if ( v2 )
    _unlock(19);
  else
    InterlockedDecrement(&Addend);
  return WCha;
}

/* ===== __wctomb_lk ===== */
/* 620EF497..620EF500  105 B */
int __cdecl _wctomb_lk(LPSTR lpMultiByteStr, WCHAR WideCharStr)
{
  int result; // eax

  result = (int)lpMultiByteStr;
  if ( lpMultiByteStr )
  {
    if ( !dword_620FF0F8 )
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
               CodePage,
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
/* 620EF500..620EF568  104 B */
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
/* 620EF570..620EF5E5  117 B */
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

/* ===== _memcpy_0 ===== */
/* 620EF5F0..620EF925  821 B */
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
        __asm { jmp     dword ptr ds:(loc_620EF7D4+4)[eax*4]; Indirect Near Jump }
        return result;
    }
  }
  else
  {
    if ( ((unsigned __int8)a1 & 3) != 0 )
    {
      if ( Size >= 4 )
        __asm { jmp     dword ptr ds:(loc_620EF64C+4)[eax*4]; Indirect Near Jump }
      __asm { jmp     dword ptr ds:TrailUp0_0[ecx*4]; jumptable 620EF625 case 0 }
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

/* ===== _strtol ===== */
/* 620EF925..620EF93C  23 B */
int __cdecl strtol(const char *String, char **EndPtr, int Radix)
{
  return strtoxl(String, EndPtr, Radix, 0);
}

/* ===== _strtoxl ===== */
/* 620EF93C..620EFB41  517 B */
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
  for ( i = a1 + 1; cbMultiByte <= 1 ? *((_BYTE *)off_620FD93C + 2 * v4) & 8 : _isctype(v4, 8); ++i )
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
            v7 = *((_BYTE *)off_620FD93C + 2 * v4) & 4;
          else
            v7 = _isctype(v4, 4);
          if ( v7 )
          {
            v8 = (char)v4 - 48;
          }
          else
          {
            if ( cbMultiByte <= 1 )
              v9 = *((_WORD *)off_620FD93C + v4) & 0x103;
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
/* 620EFB70..620EFC2C  188 B */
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
/* 620EFC30..620EFCB0  128 B */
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
    JUMPOUT(0x620EFB76);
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
/* 620EFCB0..620EFCE8  56 B */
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
/* 620EFCF0..620EFD1F  47 B */
void __usercall _alloca_probe(unsigned int a1@<eax>, char a2)
{
  char *i; // ecx

  for ( i = &a2; a1 >= 0x1000; a1 -= 4096 )
    i -= 4096;
  __asm { retn; Return Near from Procedure }
}

/* ===== __setmbcp ===== */
/* 620EFD1F..620EFECC  429 B */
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
  if ( SystemCP == dword_620FF27C )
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
  v5 = &dword_620FDE98;
  do
  {
    if ( *v5 == v2 )
    {
      v21 = 0;
      memset(&byte_620FF3A0, 0, 0x100u);
      v9 = 12 * v4;
      LOBYTE(dword_620FF3A4[63]) = 0;
      v10 = &dword_620FDEA8[12 * v4];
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
            v15 = byte_620FDE90[v21];
            do
              byte_620FF3A1[v13++] |= v15;
            while ( v13 <= v14 );
          }
        }
        ++v21;
        v10 += 2;
      }
      while ( v21 < 4 );
      dword_620FF28C = 1;
      dword_620FF27C = CodePagea;
      v16 = CPtoLCID(CodePagea);
      v17 = &dword_620FDE9C[v9];
      dword_620FF280[0] = *v17++;
      dword_620FF280[1] = *v17;
      dword_620FF4A4 = v16;
      dword_620FF280[2] = v17[1];
      goto LABEL_32;
    }
    v5 += 12;
    ++v4;
  }
  while ( (int)v5 < (int)dword_620FDF88 );
  if ( GetCPInfo(v2, &CPInfo) )
  {
    dword_620FF4A4 = 0;
    memset(&byte_620FF3A0, 0, 0x100u);
    LOBYTE(dword_620FF3A4[63]) = 0;
    dword_620FF27C = v2;
    if ( CPInfo.MaxCharSize <= 1 )
    {
      dword_620FF28C = 0;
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
            byte_620FF3A1[j] |= 4u;
          v6 += 2;
        }
        while ( *(v6 - 1) );
      }
      for ( k = 1; k < 0xFF; ++k )
        byte_620FF3A1[k] |= 8u;
      dword_620FF4A4 = CPtoLCID(v2);
      dword_620FF28C = 1;
    }
    dword_620FF280[0] = 0;
    dword_620FF280[1] = 0;
    dword_620FF280[2] = 0;
    goto LABEL_32;
  }
  if ( dword_620FF0BC )
    goto LABEL_31;
  v3 = -1;
LABEL_34:
  _unlock(25);
  return v3;
}

/* ===== _getSystemCP ===== */
/* 620EFECC..620EFF16  74 B */
UINT __cdecl getSystemCP(UINT a1)
{
  UINT result; // eax

  result = a1;
  dword_620FF0BC = 0;
  switch ( a1 )
  {
    case 0xFFFFFFFE:
      dword_620FF0BC = 1;
      return GetOEMCP();
    case 0xFFFFFFFD:
      dword_620FF0BC = 1;
      return GetACP();
    case 0xFFFFFFFC:
      result = CodePage;
      dword_620FF0BC = 1;
      break;
  }
  return result;
}

/* ===== _CPtoLCID ===== */
/* 620EFF16..620EFF49  51 B */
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
/* 620EFF49..620EFF72  41 B */
int setSBCS()
{
  int result; // eax

  memset(&byte_620FF3A0, 0, 0x100u);
  LOBYTE(dword_620FF3A4[63]) = 0;
  result = 0;
  dword_620FF27C = 0;
  dword_620FF28C = 0;
  dword_620FF4A4 = 0;
  dword_620FF280[0] = 0;
  dword_620FF280[1] = 0;
  dword_620FF280[2] = 0;
  return result;
}

/* ===== _setSBUpLow ===== */
/* 620EFF72..620F00F7  389 B */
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

  if ( GetCPInfo(dword_620FF27C, &CPInfo) )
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
    __crtGetStringTypeA(1u, SrcStr, 256, CharType, dword_620FF27C, dword_620FF4A4, 0);
    __crtLCMapStringA(dword_620FF4A4, 0x100u, SrcStr, 256, DestStr, 256, dword_620FF27C, 0);
    __crtLCMapStringA(dword_620FF4A4, 0x200u, SrcStr, 256, v9, 256, dword_620FF27C, 0);
    result = 0;
    for ( j = CharType; ; ++j )
    {
      if ( (*j & 1) != 0 )
      {
        byte_620FF3A1[result] |= 0x10u;
        v6 = DestStr[result];
      }
      else
      {
        if ( (*j & 2) == 0 )
        {
          byte_620FF2A0[result] = 0;
          goto LABEL_16;
        }
        byte_620FF3A1[result] |= 0x20u;
        v6 = v9[result];
      }
      byte_620FF2A0[result] = v6;
LABEL_16:
      if ( ++result >= 0x100 )
        return result;
    }
  }
  for ( result = 0; result < 0x100; ++result )
  {
    if ( result >= 0x41 && result <= 0x5A )
    {
      byte_620FF3A1[result] |= 0x10u;
      v7 = result + 32;
LABEL_22:
      byte_620FF2A0[result] = v7;
      continue;
    }
    if ( result >= 0x61 && result <= 0x7A )
    {
      byte_620FF3A1[result] |= 0x20u;
      v7 = result - 32;
      goto LABEL_22;
    }
    byte_620FF2A0[result] = 0;
  }
  return result;
}

/* ===== __getmbcp ===== */
/* 620F00F7..620F0107  16 B */
int __cdecl _getmbcp()
{
  return dword_620FF28C != 0 ? dword_620FF27C : 0;
}

/* ===== ___initmbctable ===== */
/* 620F0107..620F0123  28 B */
int __initmbctable()
{
  int result; // eax

  if ( !dword_62100610 )
  {
    result = _setmbcp(-3);
    dword_62100610 = 1;
  }
  return result;
}

/* ===== ___crtMessageBoxA ===== */
/* 620F0123..620F01AC  137 B */
int __cdecl __crtMessageBoxA(int a1, int a2, int a3)
{
  int v3; // ebx
  HMODULE LibraryA; // eax
  HMODULE v5; // edi

  v3 = 0;
  if ( !dword_620FF0C0 )
  {
    LibraryA = LoadLibraryA("user32.dll");
    v5 = LibraryA;
    if ( !LibraryA )
      return 0;
    dword_620FF0C0 = (int (__stdcall *)(_DWORD, _DWORD, _DWORD, _DWORD))GetProcAddress(LibraryA, "MessageBoxA");
    if ( !dword_620FF0C0 )
      return 0;
    dword_620FF0C4 = GetProcAddress(v5, "GetActiveWindow");
    dword_620FF0C8 = (int (__stdcall *)(_DWORD))GetProcAddress(v5, "GetLastActivePopup");
  }
  if ( dword_620FF0C4 )
  {
    v3 = dword_620FF0C4();
    if ( v3 )
    {
      if ( dword_620FF0C8 )
        v3 = dword_620FF0C8(v3);
    }
  }
  return dword_620FF0C0(v3, a1, a2, a3);
}

/* ===== _strncpy ===== */
/* 620F01B0..620F02AE  254 B */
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
/* 620F02AE..620F0430  386 B */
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
    if ( (Signal == 2 || Signal == 21) && !dword_620FF0DC )
    {
      if ( !SetConsoleCtrlHandler(ctrlevent_capture, 1) )
      {
        LastError = GetLastError();
        *__doserrno() = LastError;
        _unlock(1);
        goto LABEL_28;
      }
      dword_620FF0DC = 1;
    }
    switch ( Signal )
    {
      case 2:
        v5 = (void (__cdecl *)(int))dword_620FF0CC;
        dword_620FF0CC = (int)Function;
        break;
      case 15:
        v5 = (void (__cdecl *)(int))dword_620FF0D8;
        dword_620FF0D8 = (int)Function;
        break;
      case 21:
        v5 = (void (__cdecl *)(int))dword_620FF0D0;
        dword_620FF0D0 = (int)Function;
        break;
      default:
        v5 = (void (__cdecl *)(int))dword_620FF0D4;
        dword_620FF0D4 = (int)Function;
        break;
    }
    _unlock(1);
    return v5;
  }
  if ( Signal != 8 && Signal != 4 && Signal != 11 )
    goto LABEL_28;
  v2 = _getptd();
  if ( (int *)v2[20] == dword_620FDB80 )
  {
    v3 = malloc(Size);
    v2[20] = v3;
    if ( !v3 )
    {
LABEL_28:
      *_errno() = 22;
      return (_crt_signal_t)-1;
    }
    memcpy_0(v3, dword_620FDB80, Size);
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
  while ( v4 < v2[20] + 12 * dword_620FDC04 );
  return v5;
}

/* ===== _ctrlevent_capture@4 ===== */
/* 620F0430..620F0492  98 B */
BOOL __stdcall ctrlevent_capture(DWORD CtrlType)
{
  void (__cdecl *v1)(int); // esi
  int *v2; // eax
  int v3; // edi
  int v5; // [esp-4h] [ebp-10h]

  _lock(1);
  if ( CtrlType )
  {
    v1 = (void (__cdecl *)(int))dword_620FF0D0;
    v2 = &dword_620FF0D0;
    v5 = 21;
  }
  else
  {
    v1 = (void (__cdecl *)(int))dword_620FF0CC;
    v2 = &dword_620FF0CC;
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
/* 620F0492..620F0614  386 B */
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
      v2 = (void (__cdecl *)(_DWORD))dword_620FF0CC;
      v3 = &dword_620FF0CC;
      break;
    case 4:
    case 8:
    case 11:
      v4 = _getptd();
      v3 = (int *)(siglookup(Signal, v4[20]) + 8);
      v2 = (void (__cdecl *)(_DWORD))*v3;
      goto LABEL_15;
    case 15:
      v2 = (void (__cdecl *)(_DWORD))dword_620FF0D8;
      v3 = &dword_620FF0D8;
      break;
    case 21:
      v2 = (void (__cdecl *)(_DWORD))dword_620FF0D0;
      v3 = &dword_620FF0D0;
      break;
    case 22:
      v2 = (void (__cdecl *)(_DWORD))dword_620FF0D4;
      v3 = &dword_620FF0D4;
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
      v6 = dword_620FDBF8;
      if ( dword_620FDBF8 < dword_620FDBF8 + dword_620FDBFC )
      {
        v7 = 12 * dword_620FDBF8;
        do
        {
          v7 += 12;
          *(_DWORD *)(v4[20] + v7 - 4) = 0;
          ++v6;
        }
        while ( v6 < dword_620FDBF8 + dword_620FDBFC );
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
/* 620F0614..620F0651  61 B */
unsigned int __cdecl siglookup(int a1, unsigned int a2)
{
  unsigned int result; // eax

  result = a2;
  if ( *(_DWORD *)(a2 + 4) != a1 )
  {
    do
      result += 12;
    while ( result < a2 + 12 * dword_620FDC04 && *(_DWORD *)(result + 4) != a1 );
  }
  if ( result >= a2 + 12 * dword_620FDC04 || *(_DWORD *)(result + 4) != a1 )
    return 0;
  return result;
}

/* ===== ___pxcptinfoptrs ===== */
/* 620F065A..620F0663  9 B */
void **__cdecl __pxcptinfoptrs()
{
  return (void **)(_getptd() + 21);
}

/* ===== ___crtGetStringTypeA ===== */
/* 620F0663..620F07AC  329 B */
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

  v7 = dword_620FF0E0;
  if ( !dword_620FF0E0 )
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
    dword_620FF0E0 = v7;
  }
  if ( v7 != 2 )
  {
    if ( v7 == 1 )
    {
      if ( !CodePage )
        CodePage = ::CodePage;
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
    v8 = dword_620FF0F8;
  return GetStringTypeA(v8, dwInfoType, lpSrcStr, cchSrc, lpCharType);
}

/* ===== _setlocale ===== */
/* 620F07AC..620F09F2  582 B */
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
    ++dword_620FF274;
    while ( Addend )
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
      --dword_620FF274;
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
          v8 = (const char **)&off_620FE0AC;
          while ( strncmp(*v8, v5, v7) || v17 != strlen(*v8) )
          {
            ++Localea;
            v8 += 3;
            if ( (int)v8 > (int)&off_620FE0DC )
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
      while ( (int)v14 <= (int)&off_620FE0E0 );
      if ( v17 )
      {
        all = (char *)_setlocale_get_all();
        sub_620E95AE(::Destination);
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
/* 620F09F2..620F0B0D  283 B */
char *__cdecl _setlocale_set_cat(LPVOID lpMem, char *Destination)
{
  size_t v3; // eax
  int *v4; // ebx
  char Source[132]; // [esp+Ch] [ebp-A4h] BYREF
  _BYTE v7[8]; // [esp+90h] [ebp-20h] BYREF
  int v8; // [esp+98h] [ebp-18h] BYREF
  int v9; // [esp+9Ch] [ebp-14h]
  _WORD Src[4]; // [esp+A0h] [ebp-10h] BYREF
  void *v11; // [esp+A8h] [ebp-8h]
  UINT v12; // [esp+ACh] [ebp-4h]
  char *lpMema; // [esp+B8h] [ebp+8h]
  char *Destinationa; // [esp+BCh] [ebp+Ch]

  if ( !_expandlocale(Destination, Source, Src, &v8) )
    return 0;
  v3 = strlen(Source);
  Destinationa = (char *)malloc(v3 + 1);
  if ( !Destinationa )
    return 0;
  v4 = &dword_620FF0F0[(_DWORD)lpMem];
  lpMema = (&::Destination)[3 * (_DWORD)lpMem];
  v9 = *v4;
  v11 = (char *)dword_620FF130 + 6 * (_DWORD)lpMem;
  memcpy_0(v7, v11, 6u);
  v12 = CodePage;
  (&::Destination)[3 * (_DWORD)lpMem] = strcpy(Destinationa, Source);
  *v4 = Src[0];
  memcpy_0(v11, Src, 6u);
  if ( lpMem == (LPVOID)2 )
    CodePage = v8;
  if ( lpMem == (LPVOID)1 )
    dword_620FF10C = v8;
  if ( (*(&funcs_620F0AC3 + 3 * (_DWORD)lpMem))() )
  {
    (&::Destination)[3 * (_DWORD)lpMem] = lpMema;
    sub_620E95AE(Destinationa);
    *v4 = v9;
    CodePage = v12;
    return 0;
  }
  if ( lpMema != (char *)&dword_620FDF90 )
    sub_620E95AE(lpMema);
  return (&::Destination)[3 * (_DWORD)lpMem];
}

/* ===== __setlocale_get_all ===== */
/* 620F0B0D..620F0BC6  185 B */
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
  v2 = &off_620FE0B0;
  v3 = (const char **)&off_620FE0B0;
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
  while ( (int)v2 < (int)&off_620FE0E0 );
  if ( !v1 )
    return Destination;
  sub_620E95AE(Destination);
  Destination = 0;
  return (char *)off_620FE0BC;
}

/* ===== __expandlocale ===== */
/* 620F0BC6..620F0CDE  280 B */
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
    if ( __lc_strtolc(Source, Str2) || !__get_qualified_locale(Source, &dword_620FF0E4, Source) )
      return 0;
    dword_620FF0EC = (unsigned __int16)word_620FF0E8;
    __lc_lctostr(Str1, Source);
    if ( *Str2 )
      strcpy(aC, Str2);
    else
      strcpy(aC, Str1);
  }
  if ( a3 )
    memcpy_0(a3, &dword_620FF0E4, 6u);
  if ( a4 )
    memcpy_0(a4, &dword_620FF0EC, sizeof(_DWORD));
  strcpy(Destination, Str1);
  return Str1;
}

/* ===== sub_620F0CDE ===== */
/* 620F0CDE..620F0CE1  3 B */
int sub_620F0CDE()
{
  return 0;
}

/* ===== __strcats ===== */
/* 620F0CE1..620F0D06  37 B */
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
/* 620F0D06..620F0DD2  204 B */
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
/* 620F0DD2..620F0E25  83 B */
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
/* 620F0E25..620F1049  548 B */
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

  if ( !dword_620FF110 )
  {
    if ( LCMapStringW(0, 0x100u, &String2, 1, 0, 0) )
    {
      dword_620FF110 = 1;
    }
    else
    {
      if ( !LCMapStringA(0, 0x100u, String1, 1, 0, 0) )
        return 0;
      dword_620FF110 = 2;
    }
  }
  if ( cchSrc > 0 )
    cchSrc = strncnt(lpSrcStr, cchSrc);
  if ( dword_620FF110 == 2 )
    return LCMapStringA(Locale, dwMapFlags, lpSrcStr, cchSrc, lpDestStr, cchDest);
  if ( dword_620FF110 != 1 )
    return 0;
  if ( !CodePage )
    CodePage = ::CodePage;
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
/* 620F1049..620F1074  43 B */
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
/* 620F1074..620F1095  33 B */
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
/* 620F1095..620F10F3  94 B */
int __cdecl __add_12(unsigned int *a1, unsigned int *a2)
{
  if ( __addl(*a1, *a2, a1) && __addl(a1[1], 1u, a1 + 1) )
    ++a1[2];
  if ( __addl(a1[1], a2[1], a1 + 1) )
    ++a1[2];
  return __addl(a1[2], a2[2], a1 + 2);
}

/* ===== ___shl_12 ===== */
/* 620F10F3..620F1121  46 B */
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
/* 620F1121..620F114E  45 B */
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
/* 620F114E..620F1215  199 B */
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
/* 620F1215..620F16B6  1185 B */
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
        if ( v10 == byte_620FD934 )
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
        if ( v10 == byte_620FD934 )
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
          if ( v10 == byte_620FD934 )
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
              ? *((_BYTE *)off_620FD93C + 2 * (unsigned __int8)v10) & 4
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
        if ( v10 != byte_620FD934 )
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
              ? *((_BYTE *)off_620FD93C + 2 * (unsigned __int8)v10) & 4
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
          v15 = *((_BYTE *)off_620FD93C + 2 * (unsigned __int8)v10) & 4;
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
            v18 = *((_BYTE *)off_620FD93C + 2 * (unsigned __int8)v10) & 4;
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
              ? *((_BYTE *)off_620FD93C + 2 * (unsigned __int8)v10) & 4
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
/* 620F16E6..620F1722  60 B */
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
/* 620F1722..620F19B5  659 B */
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

/* ===== __dosmaperr ===== */
/* 620F19B5..620F1A28  115 B */
int *__cdecl _dosmaperr(unsigned int a1)
{
  int v1; // esi
  int *v2; // eax
  int *result; // eax

  v1 = 0;
  *__doserrno() = a1;
  v2 = &dword_620FE0E8;
  do
  {
    if ( a1 == *v2 )
    {
      result = _errno();
      *result = dword_620FE0EC[2 * v1];
      return result;
    }
    v2 += 2;
    ++v1;
  }
  while ( (int)v2 < (int)&dword_620FE250 );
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
/* 620F1A28..620F1A31  9 B */
int *__cdecl _errno()
{
  return _getptd() + 2;
}

/* ===== ___doserrno ===== */
/* 620F1A31..620F1A3A  9 B */
unsigned int *__cdecl __doserrno()
{
  return _getptd() + 3;
}

/* ===== __alloc_osfhnd ===== */
/* 620F1A3A..620F1B5D  291 B */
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
  v2 = dword_621004E0;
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
    v6 = &dword_621004E0[v1];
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
/* 620F1B5D..620F1BD9  124 B */
int __cdecl _set_osfhnd(int a1, HANDLE hHandle)
{
  int *v2; // edi

  if ( a1 < uNumber && (v2 = &dword_621004E0[a1 >> 5], *(_DWORD *)(*v2 + 36 * (a1 & 0x1F)) == -1) )
  {
    if ( dword_620FEEF4 == 1 )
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
/* 620F1BD9..620F1C58  127 B */
int __cdecl _free_osfhnd(int a1)
{
  int *v1; // edi
  int v2; // eax

  if ( a1 >= uNumber
    || (v1 = &dword_621004E0[a1 >> 5], v2 = 36 * (a1 & 0x1F) + *v1, (*(_BYTE *)(v2 + 4) & 1) == 0)
    || *(_DWORD *)v2 == -1 )
  {
    *_errno() = 9;
    *__doserrno() = 0;
    return -1;
  }
  else
  {
    if ( dword_620FEEF4 == 1 )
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
/* 620F1C58..620F1C9A  66 B */
intptr_t __cdecl _get_osfhandle(int FileHandle)
{
  int v1; // eax

  if ( FileHandle < uNumber )
  {
    v1 = dword_621004E0[FileHandle >> 5] + 36 * (FileHandle & 0x1F);
    if ( (*(_BYTE *)(v1 + 4) & 1) != 0 )
      return *(_DWORD *)v1;
  }
  *_errno() = 9;
  *__doserrno() = 0;
  return -1;
}

/* ===== __open_osfhandle ===== */
/* 620F1C9A..620F1D41  167 B */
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
  *(_BYTE *)(dword_621004E0[v6 >> 5] + 36 * (v6 & 0x1F) + 4) = v2 | 1;
  _unlock_fhandle(v6);
  return v6;
}

/* ===== __lock_fhandle ===== */
/* 620F1D41..620F1DA0  95 B */
void __cdecl _lock_fhandle(int a1)
{
  int v1; // edi
  int v2; // esi

  v1 = 36 * (a1 & 0x1F);
  v2 = v1 + dword_621004E0[a1 >> 5];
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
  EnterCriticalSection((LPCRITICAL_SECTION)(dword_621004E0[a1 >> 5] + v1 + 12));
}

/* ===== __unlock_fhandle ===== */
/* 620F1DA0..620F1DC2  34 B */
void __cdecl _unlock_fhandle(int a1)
{
  LeaveCriticalSection((LPCRITICAL_SECTION)(dword_621004E0[a1 >> 5] + 36 * (a1 & 0x1F) + 12));
}

/* ===== __fcloseall ===== */
/* 620F1DC2..620F1E43  129 B */
int __cdecl _fcloseall()
{
  int v0; // ebx
  int i; // edi
  int v2; // esi
  int v3; // eax

  v0 = 0;
  _lock(2);
  for ( i = 3; i < dword_621004C0; ++i )
  {
    v2 = 4 * i;
    v3 = *(_DWORD *)(4 * i + dword_620FF4A8);
    if ( v3 )
    {
      if ( (*(_BYTE *)(v3 + 12) & 0x83) != 0 && fclose(*(FILE **)(4 * i + dword_620FF4A8)) != -1 )
        ++v0;
      if ( i >= 20 )
      {
        DeleteCriticalSection((LPCRITICAL_SECTION)(*(_DWORD *)(v2 + dword_620FF4A8) + 32));
        sub_620E95AE(*(LPVOID *)(v2 + dword_620FF4A8));
        *(_DWORD *)(v2 + dword_620FF4A8) = 0;
      }
    }
  }
  _unlock(2);
  return v0;
}

/* ===== _fflush ===== */
/* 620F1E43..620F1E72  47 B */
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
/* 620F1E72..620F1EA0  46 B */
int __cdecl _fflush_lk(int a1)
{
  if ( _flush(a1) )
    return -1;
  if ( (*(_BYTE *)(a1 + 13) & 0x40) != 0 )
    return -(_commit(*(_DWORD *)(a1 + 16)) != 0);
  return 0;
}

/* ===== __flush ===== */
/* 620F1EA0..620F1EFC  92 B */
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

/* ===== sub_620F1EFC ===== */
/* 620F1EFC..620F1F05  9 B */
int sub_620F1EFC()
{
  return flsall(1);
}

/* ===== _flsall ===== */
/* 620F1F05..620F1FA9  164 B */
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
  for ( i = 0; i < dword_621004C0; ++i )
  {
    v4 = *(_DWORD *)(dword_620FF4A8 + 4 * i);
    if ( v4 && (*(_BYTE *)(v4 + 12) & 0x83) != 0 )
    {
      _lock_file2(i, *(_DWORD *)(dword_620FF4A8 + 4 * i));
      v5 = *(_DWORD *)(dword_620FF4A8 + 4 * i);
      v6 = *(_DWORD *)(v5 + 12);
      if ( (v6 & 0x83) != 0 )
      {
        if ( a1 == 1 )
        {
          if ( _fflush_lk(v5) != -1 )
            ++v1;
        }
        else if ( !a1 && (v6 & 2) != 0 && _fflush_lk(*(_DWORD *)(dword_620FF4A8 + 4 * i)) == -1 )
        {
          v2 = -1;
        }
      }
      _unlock_file2(i, *(_DWORD *)(dword_620FF4A8 + 4 * i));
    }
  }
  _unlock(2);
  result = v1;
  if ( a1 != 1 )
    return v2;
  return result;
}

/* ===== __toupper ===== */
/* 620F1FA9..620F1FB1  8 B */
int __cdecl _toupper(int C)
{
  return C - 32;
}

/* ===== _toupper ===== */
/* 620F1FB1..620F2020  111 B */
int __cdecl toupper(int C)
{
  int v1; // ebx
  int result; // eax
  int Ca; // [esp+8h] [ebp+4h]

  v1 = 0;
  if ( dword_620FF0F8 )
  {
    InterlockedIncrement(&Addend);
    if ( dword_620FF274 )
    {
      InterlockedDecrement(&Addend);
      _lock(19);
      v1 = 1;
    }
    Ca = toupper_0(C);
    if ( v1 )
      _unlock(19);
    else
      InterlockedDecrement(&Addend);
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
/* 620F2020..620F20EC  204 B */
int __cdecl toupper_0(int C)
{
  int result; // eax
  int v2; // ebx
  int v3; // eax
  int v4; // eax
  CHAR DestStr[4]; // [esp+4h] [ebp-4h] BYREF

  if ( dword_620FF0F8 )
  {
    v2 = C;
    if ( (C >= 256 || (cbMultiByte <= 1 ? (v3 = *((_BYTE *)off_620FD93C + 2 * C) & 2) : (v3 = _isctype(C, 2)), v3))
      && (*((char *)off_620FD93C + 2 * BYTE1(v2) + 1) >= 0
        ? (LOWORD(C) = (unsigned __int8)v2,
           v4 = __crtLCMapStringA(dword_620FF0F8, 0x200u, (LPCSTR)&C, 1, DestStr, 3, 0, 1))
        : (LOBYTE(C) = BYTE1(v2),
           *(_WORD *)((char *)&C + 1) = (unsigned __int8)v2,
           v4 = __crtLCMapStringA(dword_620FF0F8, 0x200u, (LPCSTR)&C, 2, DestStr, 3, 0, 1)),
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
/* 620F20EC..620F217D  145 B */
int __init_time()
{
  int v0; // eax
  void *v1; // esi

  if ( dword_620FF104 )
  {
    v0 = sub_620EECF4(1, 172);
    v1 = (void *)v0;
    if ( !v0 )
      return 1;
    if ( _get_lc_time(v0) )
    {
      _free_lc_time(v1);
      sub_620E95AE(v1);
      return 1;
    }
    Src = v1;
    _free_lc_time(dword_620FF114);
    sub_620E95AE(dword_620FF114);
    dword_620FF114 = v1;
  }
  else
  {
    Src = off_620FE9D0;
    _free_lc_time(dword_620FF114);
    sub_620E95AE(dword_620FF114);
    dword_620FF114 = 0;
  }
  return 0;
}

/* ===== __get_lc_time ===== */
/* 620F217D..620F24CB  846 B */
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

  Locale = (unsigned __int16)word_620FF14E;
  v44 = (unsigned __int16)word_620FF150;
  if ( !a1 )
    return -1;
  v2 = __getlocaleinfo(1, (unsigned __int16)word_620FF14E, 0x31u, a1 + 4);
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
/* 620F24CB..620F265B  400 B */
void __cdecl _free_lc_time(LPVOID *a1)
{
  if ( a1 )
  {
    sub_620E95AE(a1[1]);
    sub_620E95AE(a1[2]);
    sub_620E95AE(a1[3]);
    sub_620E95AE(a1[4]);
    sub_620E95AE(a1[5]);
    sub_620E95AE(a1[6]);
    sub_620E95AE(*a1);
    sub_620E95AE(a1[8]);
    sub_620E95AE(a1[9]);
    sub_620E95AE(a1[10]);
    sub_620E95AE(a1[11]);
    sub_620E95AE(a1[12]);
    sub_620E95AE(a1[13]);
    sub_620E95AE(a1[7]);
    sub_620E95AE(a1[14]);
    sub_620E95AE(a1[15]);
    sub_620E95AE(a1[16]);
    sub_620E95AE(a1[17]);
    sub_620E95AE(a1[18]);
    sub_620E95AE(a1[19]);
    sub_620E95AE(a1[20]);
    sub_620E95AE(a1[21]);
    sub_620E95AE(a1[22]);
    sub_620E95AE(a1[23]);
    sub_620E95AE(a1[24]);
    sub_620E95AE(a1[25]);
    sub_620E95AE(a1[26]);
    sub_620E95AE(a1[27]);
    sub_620E95AE(a1[28]);
    sub_620E95AE(a1[29]);
    sub_620E95AE(a1[30]);
    sub_620E95AE(a1[31]);
    sub_620E95AE(a1[32]);
    sub_620E95AE(a1[33]);
    sub_620E95AE(a1[34]);
    sub_620E95AE(a1[35]);
    sub_620E95AE(a1[36]);
    sub_620E95AE(a1[37]);
    sub_620E95AE(a1[38]);
    sub_620E95AE(a1[39]);
    sub_620E95AE(a1[40]);
    sub_620E95AE(a1[41]);
    sub_620E95AE(a1[42]);
  }
}

/* ===== ___init_numeric ===== */
/* 620F265B..620F2830  469 B */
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

  v0 = (unsigned __int16)word_620FF14A;
  if ( dword_620FF100 )
  {
    v1 = __getlocaleinfo(1, (unsigned __int16)word_620FF14A, 0xEu, (int)&dword_620FF118);
    v2 = __getlocaleinfo(1, v0, 0xFu, (int)&dword_620FF11C) | v1;
    v3 = __getlocaleinfo(1, v0, 0x10u, (int)&dword_620FF120) | v2;
    fix_grouping(dword_620FF120);
    if ( v3 )
    {
      sub_620E95AE(dword_620FF118);
      sub_620E95AE(dword_620FF11C);
      sub_620E95AE(dword_620FF120);
      dword_620FF118 = 0;
      dword_620FF11C = 0;
      dword_620FF120 = 0;
      return -1;
    }
    if ( *off_620FEAB8 != (int (*)[2])dword_620FEA80 )
    {
      sub_620E95AE(*off_620FEAB8);
      sub_620E95AE(off_620FEAB8[1]);
      sub_620E95AE(off_620FEAB8[2]);
    }
    *off_620FEAB8 = (int (*)[2])dword_620FF118;
    off_620FEAB8[1] = (int (*)[2])dword_620FF11C;
    off_620FEAB8[2] = (int (*)[2])dword_620FF120;
    v5 = *(_BYTE *)*off_620FEAB8;
    dword_620FD938 = 1;
    byte_620FD934 = v5;
  }
  else
  {
    sub_620E95AE(dword_620FF118);
    sub_620E95AE(dword_620FF11C);
    sub_620E95AE(dword_620FF120);
    dword_620FF118 = 0;
    dword_620FF11C = 0;
    dword_620FF120 = 0;
    *off_620FEAB8 = (int (*)[2])malloc(2u);
    if ( !*off_620FEAB8 )
      return -1;
    strcpy((char *)*off_620FEAB8, ".");
    off_620FEAB8[1] = (int (*)[2])malloc(2u);
    v6 = (int *)off_620FEAB8[1];
    if ( !v6 )
      return -1;
    *(_BYTE *)v6 = 0;
    off_620FEAB8[2] = (int (*)[2])malloc(2u);
    v7 = (int *)off_620FEAB8[2];
    if ( !v7 )
      return -1;
    *(_BYTE *)v7 = 0;
    v8 = *(_BYTE *)*off_620FEAB8;
    dword_620FD938 = 1;
    byte_620FD934 = v8;
  }
  return 0;
}

/* ===== _fix_grouping ===== */
/* 620F2830..620F2867  55 B */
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
/* 620F2867..620F2932  203 B */
int __init_monetary()
{
  int v0; // eax
  _DWORD *v1; // esi

  if ( dword_620FF0FC )
  {
    v0 = sub_620EECF4(1, 48);
    v1 = (_DWORD *)v0;
    if ( !v0 )
      return 1;
    if ( _get_lc_lconv(v0) )
    {
      _free_lc_lconv(v1);
      sub_620E95AE(v1);
      return 1;
    }
    *v1 = *off_620FEAB8;
    v1[1] = off_620FEAB8[1];
    v1[2] = off_620FEAB8[2];
    off_620FEAB8 = (int (**)[2])v1;
    _free_lc_lconv(dword_620FF124);
    sub_620E95AE(dword_620FF124);
    dword_620FF124 = v1;
  }
  else
  {
    off_620FEA88 = *off_620FEAB8;
    off_620FEA8C[0] = (int *)off_620FEAB8[1];
    off_620FEA90[0] = (int *)off_620FEAB8[2];
    off_620FEAB8 = &off_620FEA88;
    _free_lc_lconv(dword_620FF124);
    sub_620E95AE(dword_620FF124);
    dword_620FF124 = 0;
  }
  return 0;
}

/* ===== __get_lc_lconv ===== */
/* 620F2932..620F2A54  290 B */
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

  v1 = (unsigned __int16)word_620FF144;
  if ( !a1 )
    return -1;
  v3 = __getlocaleinfo(1, (unsigned __int16)word_620FF144, 0x15u, a1 + 12);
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
/* 620F2A54..620F2A8B  55 B */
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
/* 620F2A8B..620F2AD9  78 B */
void __cdecl _free_lc_lconv(LPVOID *a1)
{
  if ( a1 )
  {
    if ( a1[3] != &dword_620FF180 )
    {
      sub_620E95AE(a1[3]);
      sub_620E95AE(a1[4]);
      sub_620E95AE(a1[5]);
      sub_620E95AE(a1[6]);
      sub_620E95AE(a1[7]);
      sub_620E95AE(a1[8]);
      sub_620E95AE(a1[9]);
    }
  }
}

/* ===== ___init_ctype ===== */
/* 620F2AD9..620F2D1E  581 B */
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
  if ( dword_620FF0F8 )
  {
    if ( !CodePage && __getlocaleinfo(0, (unsigned __int16)word_620FF13C, 0x1004u, (int)&CodePage) )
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
    if ( !GetCPInfo(CodePage, &CPInfo) || CPInfo.MaxCharSize > 2 )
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
      off_620FD940 = v9;
      off_620FD93C = (char *)lpMem + 2;
      if ( dword_620FF128 )
        sub_620E95AE(dword_620FF128);
      dword_620FF128 = lpMem;
      if ( dword_620FF12C )
        sub_620E95AE(dword_620FF12C);
      dword_620FF12C = v16;
    }
    else
    {
LABEL_38:
      sub_620E95AE(lpMem);
      sub_620E95AE(v16);
      v0 = 1;
    }
    sub_620E95AE((LPVOID)lpSrcStr);
    sub_620E95AE((LPVOID)v17);
    return v0;
  }
  else
  {
    off_620FD93C = &_ctype[1];
    off_620FD940 = &_ctype[1];
    sub_620E95AE(dword_620FF128);
    sub_620E95AE(dword_620FF12C);
    dword_620FF128 = 0;
    dword_620FF12C = 0;
    return 0;
  }
}

/* ===== sub_620F2D1E ===== */
/* 620F2D1E..620F2D21  3 B */
int sub_620F2D1E()
{
  return 0;
}

/* ===== _strcspn ===== */
/* 620F2D30..620F2D6E  62 B */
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
/* 620F2D70..620F2DAA  58 B */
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
/* 620F2DAA..620F2F27  381 B */
int __cdecl __get_qualified_locale(char *a1, _WORD *a2, int a3)
{
  char *v3; // eax
  int v4; // edi

  if ( !dword_620FF174 )
  {
    if ( IsThisWindowsNT() )
      dword_620FF174 = (int (__stdcall *)(_DWORD, _DWORD, _DWORD, _DWORD))GetLocaleInfoA;
    else
      dword_620FF174 = (int (__stdcall *)(_DWORD, _DWORD, _DWORD, _DWORD))crtGetLocaleInfoA;
  }
  if ( !a1 )
    goto LABEL_20;
  dword_620FF164 = a1;
  if ( *a1 )
    TranslateName(&off_620FE7C0, 64, &dword_620FF164);
  v3 = a1 + 64;
  dword_620FF168 = a1 + 64;
  if ( a1 != (char *)-64 && *v3 )
  {
    TranslateName(&off_620FE708, 22, &dword_620FF168);
    v3 = dword_620FF168;
  }
  dword_620FF16C = 0;
  if ( !dword_620FF164 || !*dword_620FF164 )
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
  if ( dword_620FF16C )
  {
    v4 = ProcessCodePage(a1 + 128);
    if ( v4 )
    {
      if ( IsValidCodePage((unsigned __int16)v4) && IsValidLocale(Locale, 1u) )
      {
        if ( a2 )
        {
          *a2 = Locale;
          a2[1] = dword_620FF170;
          a2[2] = v4;
        }
        if ( !a3 )
          return 1;
        if ( dword_620FF174(Locale, 4097, a3, 64) && dword_620FF174(dword_620FF170, 4098, a3 + 64, 64) )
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
/* 620F2F27..620F2F7F  88 B */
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
/* 620F2F7F..620F3006  135 B */
int GetLcidFromLangCountry()
{
  size_t v0; // eax
  int result; // eax

  dword_620FF160 = strlen(dword_620FF164) == 3;
  v0 = strlen(dword_620FF168);
  Locale = 0;
  dword_620FF158 = v0 == 3;
  if ( dword_620FF160 )
    MaxCount = 2;
  else
    MaxCount = GetPrimaryLen(dword_620FF164);
  EnumSystemLocalesA(LangCountryEnumProc, 1u);
  result = dword_620FF16C;
  if ( (dword_620FF16C & 0x100) == 0 || (dword_620FF16C & 0x200) == 0 || (dword_620FF16C & 7) == 0 )
    dword_620FF16C = 0;
  return result;
}

/* ===== _LangCountryEnumProc@4 ===== */
/* 620F3006..620F320A  516 B */
BOOL __stdcall LangCountryEnumProc(LPSTR a1)
{
  int v1; // esi
  int v2; // eax
  int v4; // eax
  char String2[120]; // [esp+Ch] [ebp-78h] BYREF

  v1 = LcidFromHexString(a1);
  v2 = -(dword_620FF158 != 0);
  LOWORD(v2) = v2 & 0xF005;
  if ( !dword_620FF174(v1, v2 + 4098, String2, 120) )
    goto LABEL_17;
  if ( !_strcmpi(dword_620FF168, String2) )
  {
    if ( !dword_620FF174(v1, dword_620FF160 != 0 ? 3 : 4097, String2, 120) )
    {
LABEL_17:
      dword_620FF16C = 0;
      return 1;
    }
    if ( !_strcmpi(dword_620FF164, String2) )
    {
      LOWORD(dword_620FF16C) = dword_620FF16C | 0x304;
      dword_620FF170 = v1;
LABEL_6:
      Locale = v1;
      goto LABEL_15;
    }
    if ( (dword_620FF16C & 2) == 0 )
    {
      if ( MaxCount && !_strnicmp(dword_620FF164, String2, MaxCount) )
      {
        dword_620FF16C |= 2u;
        dword_620FF170 = v1;
        if ( strlen(dword_620FF164) == MaxCount )
          goto LABEL_6;
      }
      else if ( (dword_620FF16C & 1) == 0 && TestDefaultCountry(v1) )
      {
        dword_620FF16C |= 1u;
        dword_620FF170 = v1;
      }
    }
  }
LABEL_15:
  if ( (dword_620FF16C & 0x300) != 0x300 )
  {
    if ( !dword_620FF174(v1, dword_620FF160 != 0 ? 3 : 4097, String2, 120) )
      goto LABEL_17;
    if ( _strcmpi(dword_620FF164, String2) )
    {
      if ( dword_620FF160 || !MaxCount || _strnicmp(dword_620FF164, String2, MaxCount) )
        return ((unsigned int)~dword_620FF16C >> 2) & 1;
      v4 = TestDefaultLanguage(v1, 0);
    }
    else
    {
      BYTE1(dword_620FF16C) |= 2u;
      if ( dword_620FF160 || !MaxCount || strlen(dword_620FF164) != MaxCount )
        goto LABEL_28;
      v4 = TestDefaultLanguage(v1, 1);
    }
    if ( v4 )
    {
LABEL_28:
      BYTE1(dword_620FF16C) |= 1u;
      if ( !Locale )
        Locale = v1;
    }
  }
  return ((unsigned int)~dword_620FF16C >> 2) & 1;
}

/* ===== _GetLcidFromLanguage ===== */
/* 620F320A..620F3260  86 B */
BOOL GetLcidFromLanguage()
{
  size_t v0; // eax
  BOOL result; // eax

  v0 = strlen(dword_620FF164);
  dword_620FF160 = v0 == 3;
  if ( v0 == 3 )
    MaxCount = 2;
  else
    MaxCount = GetPrimaryLen(dword_620FF164);
  result = EnumSystemLocalesA(LanguageEnumProc, 1u);
  if ( (dword_620FF16C & 4) == 0 )
    dword_620FF16C = 0;
  return result;
}

/* ===== _LanguageEnumProc@4 ===== */
/* 620F3260..620F331D  189 B */
BOOL __stdcall LanguageEnumProc(LPSTR a1)
{
  int v1; // esi
  int v2; // eax
  int v4; // eax
  char String2[120]; // [esp+4h] [ebp-78h] BYREF

  v1 = LcidFromHexString(a1);
  v2 = -(dword_620FF160 != 0);
  LOWORD(v2) = v2 & 0xF002;
  if ( !dword_620FF174(v1, v2 + 4097, String2, 120) )
  {
    dword_620FF16C = 0;
    return 1;
  }
  if ( _strcmpi(dword_620FF164, String2) )
  {
    if ( dword_620FF160 || !MaxCount || _strnicmp(dword_620FF164, String2, MaxCount) )
      return ((unsigned int)~dword_620FF16C >> 2) & 1;
    v4 = TestDefaultLanguage(v1, 0);
  }
  else
  {
    if ( dword_620FF160 )
    {
LABEL_11:
      dword_620FF16C |= 4u;
      dword_620FF170 = v1;
      Locale = v1;
      return ((unsigned int)~dword_620FF16C >> 2) & 1;
    }
    v4 = TestDefaultLanguage(v1, 1);
  }
  if ( v4 )
    goto LABEL_11;
  return ((unsigned int)~dword_620FF16C >> 2) & 1;
}

/* ===== _GetLcidFromCountry ===== */
/* 620F331D..620F3354  55 B */
BOOL GetLcidFromCountry()
{
  BOOL result; // eax

  dword_620FF158 = strlen(dword_620FF168) == 3;
  result = EnumSystemLocalesA(CountryEnumProc, 1u);
  if ( (dword_620FF16C & 4) == 0 )
    dword_620FF16C = 0;
  return result;
}

/* ===== _CountryEnumProc@4 ===== */
/* 620F3354..620F33DA  134 B */
unsigned int __stdcall CountryEnumProc(LPSTR a1)
{
  int v1; // esi
  int v2; // eax
  char String2[120]; // [esp+4h] [ebp-78h] BYREF

  v1 = LcidFromHexString(a1);
  v2 = -(dword_620FF158 != 0);
  LOWORD(v2) = v2 & 0xF005;
  if ( dword_620FF174(v1, v2 + 4098, String2, 120) )
  {
    if ( !_strcmpi(dword_620FF168, String2) )
    {
      if ( TestDefaultCountry(v1) )
      {
        dword_620FF16C |= 4u;
        dword_620FF170 = v1;
        Locale = v1;
      }
    }
    return ((unsigned int)~dword_620FF16C >> 2) & 1;
  }
  else
  {
    dword_620FF16C = 0;
    return 1;
  }
}

/* ===== _GetLcidFromDefault ===== */
/* 620F33DA..620F33F4  26 B */
LCID GetLcidFromDefault()
{
  LCID result; // eax

  LOWORD(dword_620FF16C) = dword_620FF16C | 0x104;
  result = GetUserDefaultLCID();
  dword_620FF170 = result;
  Locale = result;
  return result;
}

/* ===== _ProcessCodePage ===== */
/* 620F33F4..620F345A  102 B */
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
    result = dword_620FF174(dword_620FF170, 11, v3, 8);
  }
  else
  {
    result = dword_620FF174(dword_620FF170, 4100, v3, 8);
  }
  if ( !result )
    return result;
  v1 = v3;
  return atol(v1);
}

/* ===== _TestDefaultCountry ===== */
/* 620F345A..620F3479  31 B */
int __cdecl TestDefaultCountry(__int16 a1)
{
  int *v1; // eax

  v1 = dword_620FE6F4;
  while ( a1 != *(_WORD *)v1 )
  {
    v1 = (int *)((char *)v1 + 2);
    if ( (int)v1 >= (int)&off_620FE708 )
      return 1;
  }
  return 0;
}

/* ===== _TestDefaultLanguage ===== */
/* 620F3479..620F34DB  98 B */
BOOL __cdecl TestDefaultLanguage(int a1, int a2)
{
  int v2; // eax
  int PrimaryLen; // esi
  BOOL result; // eax
  _BYTE v5[120]; // [esp+0h] [ebp-78h] BYREF

  v2 = a1 & 0x3FF;
  BYTE1(v2) |= 4u;
  result = 0;
  if ( dword_620FF174(v2, 1, v5, 120) )
  {
    if ( a1 == LcidFromHexString(v5) )
      return 1;
    if ( !a2 )
      return 1;
    PrimaryLen = GetPrimaryLen(dword_620FF164);
    if ( PrimaryLen != strlen(dword_620FF164) )
      return 1;
  }
  return result;
}

/* ===== _IsThisWindowsNT ===== */
/* 620F34DB..620F3511  54 B */
BOOL IsThisWindowsNT()
{
  struct _OSVERSIONINFOA VersionInformation; // [esp+0h] [ebp-94h] BYREF

  VersionInformation.dwOSVersionInfoSize = 148;
  return GetVersionExA(&VersionInformation) && VersionInformation.dwPlatformId == 2;
}

/* ===== _crtGetLocaleInfoA@16 ===== */
/* 620F3511..620F35F7  230 B */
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
    v7 = dword_620FE250[11 * v6];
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
      v9 = (const char *)&dword_620FE260[11 * v6];
      break;
    case 7u:
      v9 = (const char *)&dword_620FE268[11 * v6];
      break;
    case 0xBu:
      v9 = (const char *)&dword_620FE26C[11 * v6];
      break;
    case 0x1001u:
      v9 = (&off_620FE25C)[11 * v6];
      break;
    case 0x1002u:
      v9 = (&off_620FE264)[11 * v6];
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
/* 620F35F7..620F3630  57 B */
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
/* 620F3630..620F3651  33 B */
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
/* 620F3651..620F3871  544 B */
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
/* 620F3871..620F38ED  124 B */
void __cdecl __multtenpow12(_WORD *a1, int a2, int a3)
{
  int *v3; // ebx
  char v4; // al
  int v5; // eax
  int *v6; // esi
  _DWORD *v7; // esi
  __int64 v8; // [esp+4h] [ebp-Ch] BYREF
  int v9; // [esp+Ch] [ebp-4h]

  v3 = &dword_620FEAC0[-24];
  if ( a2 )
  {
    if ( a2 < 0 )
    {
      a2 = -a2;
      v3 = &dword_620FEC20[-24];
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

/* ===== _fclose ===== */
/* 620F38ED..620F391E  49 B */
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
/* 620F391E..620F396A  76 B */
int __cdecl _fclose_lk(int a1)
{
  int v1; // edi

  v1 = -1;
  if ( (*(_BYTE *)(a1 + 12) & 0x83) != 0 )
  {
    v1 = _flush((_DWORD *)a1);
    _freebuf(a1);
    if ( _close(*(_DWORD *)(a1 + 16)) >= 0 )
    {
      if ( *(_DWORD *)(a1 + 28) )
      {
        sub_620E95AE(*(LPVOID *)(a1 + 28));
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

/* ===== __commit ===== */
/* 620F396A..620F39FD  147 B */
int __cdecl _commit(int FileHandle)
{
  int *v1; // edi
  int v2; // esi
  void *osfhandle; // eax
  DWORD LastError; // esi

  if ( FileHandle < uNumber )
  {
    v1 = &dword_621004E0[FileHandle >> 5];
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

/* ===== __Getdays ===== */
/* 620F39FD..620F3A8C  143 B */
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
/* 620F3A8C..620F3B21  149 B */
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
/* 620F3B21..620F3D53  562 B */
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

/* ===== sub_620F3D6E ===== */
/* 620F3D6E..620F3E68  250 B */
unsigned int __cdecl sub_620F3D6E(unsigned __int8 *a1, unsigned int a2, unsigned __int8 *a3, int a4, void *a5)
{
  void *v5; // eax
  unsigned __int8 *v6; // esi
  unsigned __int8 v7; // al
  char *v8; // esi
  int v10; // [esp+Ch] [ebp-8h]
  unsigned int v11; // [esp+10h] [ebp-4h] BYREF

  v11 = a2;
  InterlockedIncrement(&Addend);
  if ( dword_620FF274 )
  {
    InterlockedDecrement(&Addend);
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
        dword_620FF26C = 0;
        v8 = (char *)(v6 + 1);
        if ( *v8 == 35 )
        {
          dword_620FF26C = 1;
          ++v8;
        }
        _expandtime(*v8, a4, &a1, &v11, a5);
        v6 = (unsigned __int8 *)(v8 + 1);
      }
      else
      {
        if ( *((char *)off_620FD93C + 2 * v7 + 1) < 0 && v11 > 1 )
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
    InterlockedDecrement(&Addend);
  if ( !v11 )
    return 0;
  *a1 = 0;
  return a2 - v11;
}

/* ===== __expandtime ===== */
/* 620F3E68..620F4257  1007 B */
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
          dword_620FF270 = dword_620FF26C;
          return _store_num(*a2, 2, a3, a4);
        }
        if ( a1 == 85 )
        {
          dword_620FF270 = dword_620FF26C;
          v7 = a2;
          v9 = a2[6];
        }
        else
        {
          if ( a1 != 87 )
          {
            if ( a1 == 88 )
            {
              dword_620FF26C = 0;
              return _store_winword(*(char **)(a5 + 168), (int)a2, (int)a3, (int)a4, a5);
            }
            else
            {
              result = a1 - 89;
              if ( a1 == 89 )
              {
                dword_620FF270 = dword_620FF26C;
                return _store_num(a2[5] % 100 + 100 * (a2[5] / 100 + 19), 4, a3, a4);
              }
            }
            return result;
          }
          dword_620FF270 = dword_620FF26C;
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
            dword_620FF270 = dword_620FF26C;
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
            dword_620FF270 = dword_620FF26C;
            return _store_num(a2[2], 2, a3, a4);
          default:
            result = a1 - 73;
            if ( a1 != 73 )
              return result;
            dword_620FF270 = dword_620FF26C;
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
        dword_620FF270 = dword_620FF26C;
        v15 = a3;
        v12 = a2[4];
        v13 = 2;
        break;
      case 'a':
        return _store_str(*(_DWORD *)(a5 + 4 * a2[6]), a3, a4);
      case 'b':
        return _store_str(*(_DWORD *)(a5 + 4 * a2[4] + 56), a3, a4);
      case 'c':
        if ( dword_620FF26C )
        {
          dword_620FF26C = 0;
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
        dword_620FF270 = dword_620FF26C;
        return _store_num(a2[3], 2, a3, a4);
      default:
        result = a1 - 106;
        if ( a1 != 106 )
          return result;
        v17 = a4;
        dword_620FF270 = dword_620FF26C;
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
      dword_620FF270 = dword_620FF26C;
      return _store_num(a2[6], 1, a3, a4);
    case 'x':
      if ( !dword_620FF26C )
        return _store_winword(*(char **)(a5 + 160), (int)a2, (int)a3, (int)a4, a5);
      dword_620FF26C = 0;
      return _store_winword(*(char **)(a5 + 164), (int)a2, (int)a3, (int)a4, a5);
    case 'y':
      v16 = a4;
      dword_620FF270 = dword_620FF26C;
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
/* 620F4257..620F427E  39 B */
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
/* 620F427E..620F42ED  111 B */
int __cdecl _store_num(int a1, unsigned int a2, _DWORD *a3, unsigned int *a4)
{
  int result; // eax
  unsigned int v5; // ecx
  int v6; // [esp+4h] [ebp-4h]

  result = 0;
  v6 = 0;
  if ( dword_620FF270 )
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
/* 620F42ED..620F4336  73 B */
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
/* 620F4336..620F4605  719 B */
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
    dword_620FF270 = 0;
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
              if ( *((char *)off_620FD93C + 2 * (unsigned __int8)v10 + 1) < 0 )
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
            dword_620FF270 = 1;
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
            dword_620FF270 = 1;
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
            dword_620FF270 = 1;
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
              if ( *((char *)off_620FD93C + 2 * *v20 + 1) < 0 && *a4 > 1u )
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
            dword_620FF270 = 1;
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
              if ( *((char *)off_620FD93C + 2 * v16 + 1) < 0 && *a4 > 1u )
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
            dword_620FF270 = 1;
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
            dword_620FF270 = 1;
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
/* 620F4605..620F473D  312 B */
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
      sub_620E95AE(v4);
      return -1;
    }
    strncpy(v9, v4, LocaleInfoA);
    if ( v15 )
      sub_620E95AE(v4);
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
        v13 = *((_BYTE *)off_620FD93C + 2 * v12) & 4;
      else
        v13 = _isctype(v12, 4);
      if ( !v13 )
        break;
      ++v11;
      *(_BYTE *)a4 = v12 + 10 * *(_BYTE *)a4 - 48;
    }
    while ( (int)v11 < (int)&dword_620FF180 );
  }
  return 0;
}

/* ===== sub_620F473D ===== */
/* 620F473D..620F4743  6 B */
int (**sub_620F473D())[2]
{
  return off_620FEAB8;
}

/* ===== ___crtGetStringTypeW ===== */
/* 620F4743..620F4908  453 B */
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

  v6 = dword_620FF184;
  if ( !dword_620FF184 )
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
    dword_620FF184 = v6;
  }
  if ( v6 == 1 )
    return GetStringTypeW(dwInfoType, lpSrcStr, cchSrc, lpCharType);
  if ( v6 == 2 )
  {
    if ( !CodePage )
      CodePage = ::CodePage;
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
              v14 = dword_620FF0F8;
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
/* 620F4908..620F4935  45 B */
char *__cdecl _itoa(int Value, char *Buffer, int Radix)
{
  if ( Radix == 10 && Value < 0 )
    xtoa(Value, Buffer, 10, 1);
  else
    xtoa(Value, Buffer, Radix, 0);
  return Buffer;
}

/* ===== _xtoa ===== */
/* 620F4935..620F4991  92 B */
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
/* 620F4991..620F49BB  42 B */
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
/* 620F49BB..620F49D6  27 B */
char *__cdecl _ultoa(unsigned int Value, char *Buffer, int Radix)
{
  xtoa(Value, Buffer, Radix, 0);
  return Buffer;
}

/* ===== __i64toa ===== */
/* 620F49D6..620F4A07  49 B */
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
/* 620F4A07..620F4A8D  134 B */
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
/* 620F4A8D..620F4AA8  27 B */
char *__cdecl _ui64toa(unsigned __int64 Value, char *Buffer, int Radix)
{
  x64toa(Value, Buffer, Radix, 0);
  return Buffer;
}

/* ===== __strcmpi ===== */
/* 620F4AB0..620F4B80  208 B */
int __cdecl _strcmpi(const char *String1, const char *String2)
{
  int result; // eax
  char v5; // t0
  int v6; // eax
  int v7; // ebx
  int v8; // ebx
  int v9; // [esp-4h] [ebp-14h]
  int v10; // [esp+0h] [ebp-10h]

  if ( dword_620FF0F8 )
  {
    _InterlockedIncrement(&Addend);
    if ( dword_620FF274 > 0 )
    {
      _InterlockedDecrement(&Addend);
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
      _InterlockedDecrement(&Addend);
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
/* 620F4B80..620F4C81  257 B */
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
    if ( dword_620FF0F8 )
    {
      _InterlockedIncrement(&Addend);
      if ( dword_620FF274 > 0 )
      {
        _InterlockedDecrement(&Addend);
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
        _InterlockedDecrement(&Addend);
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
/* 620F4C81..620F4D0C  139 B */
int __cdecl atol(const char *String)
{
  int v3; // esi
  const char *v4; // edi
  int v5; // ebp
  int v6; // ebx
  int result; // eax

  while ( cbMultiByte <= 1
        ? *((_BYTE *)off_620FD93C + 2 * *(unsigned __int8 *)String) & 8
        : _isctype(*(unsigned __int8 *)String, 8) )
    ++String;
  v3 = *(unsigned __int8 *)String;
  v4 = String + 1;
  v5 = v3;
  if ( v3 == 45 || v3 == 43 )
    v3 = *(unsigned __int8 *)v4++;
  v6 = 0;
  while ( cbMultiByte <= 1 ? *((_BYTE *)off_620FD93C + 2 * v3) & 4 : _isctype(v3, 4) )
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
/* 620F4D17..620F4DD1  186 B */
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
        ? *((_BYTE *)off_620FD93C + 2 * *(unsigned __int8 *)String) & 8
        : _isctype(*(unsigned __int8 *)String, 8) )
    ++String;
  v3 = *(unsigned __int8 *)String;
  v4 = String + 1;
  v10 = v3;
  if ( v3 == 45 || v3 == 43 )
    v3 = *(unsigned __int8 *)v4++;
  v5 = 0;
  v6 = 0;
  while ( cbMultiByte <= 1 ? *((_BYTE *)off_620FD93C + 2 * v3) & 4 : _isctype(v3, 4) )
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

/* ===== __close ===== */
/* 620F4DD1..620F4E2E  93 B */
int __cdecl _close(int FileHandle)
{
  int v1; // edi

  if ( FileHandle < uNumber && (*(_BYTE *)(dword_621004E0[FileHandle >> 5] + 36 * (FileHandle & 0x1F) + 4) & 1) != 0 )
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
/* 620F4E2E..620F4EB1  131 B */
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
  *(_BYTE *)(dword_621004E0[FileHandle >> 5] + 36 * (FileHandle & 0x1F) + 4) = 0;
  if ( !LastError )
    return 0;
  _dosmaperr(LastError);
  return -1;
}

/* ===== __freebuf ===== */
/* 620F4EB1..620F4EDC  43 B */
int __cdecl _freebuf(int a1)
{
  int result; // eax

  result = *(_DWORD *)(a1 + 12);
  if ( (result & 0x83) != 0 && (result & 8) != 0 )
  {
    sub_620E95AE(*(LPVOID *)(a1 + 8));
    *(_WORD *)(a1 + 12) &= 0xFBF7u;
    result = 0;
    *(_DWORD *)a1 = 0;
    *(_DWORD *)(a1 + 8) = 0;
    *(_DWORD *)(a1 + 4) = 0;
  }
  return result;
}

/* ===== ___tzset ===== */
/* 620F4EDC..620F4F0A  46 B */
void __tzset()
{
  if ( !dword_620FF240 )
  {
    _lock(11);
    if ( !dword_620FF240 )
    {
      _tzset_lk();
      ++dword_620FF240;
    }
    _unlock(11);
  }
}

/* ===== __tzset ===== */
/* 620F4F0A..620F4F20  22 B */
void __cdecl _tzset()
{
  _lock(11);
  _tzset_lk();
  _unlock(11);
}

/* ===== __tzset_lk ===== */
/* 620F4F20..620F51A7  647 B */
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
  dword_620FEE20 = -1;
  dword_620FEE10 = -1;
  dword_620FF188 = 0;
  v0 = getenv("TZ");
  v1 = v0;
  if ( !v0 )
  {
    _unlock(12);
    if ( GetTimeZoneInformation(&TimeZoneInformation) == -1 )
      return;
    dword_620FED7C = 60 * TimeZoneInformation.Bias;
    dword_620FF188 = 1;
    if ( TimeZoneInformation.StandardDate.wMonth )
      dword_620FED7C = 60 * TimeZoneInformation.StandardBias + 60 * TimeZoneInformation.Bias;
    if ( TimeZoneInformation.DaylightDate.wMonth && TimeZoneInformation.DaylightBias )
    {
      dword_620FED80 = 1;
      dword_620FED84 = 60 * (TimeZoneInformation.DaylightBias - TimeZoneInformation.StandardBias);
    }
    else
    {
      dword_620FED80 = 0;
      dword_620FED84 = 0;
    }
    if ( !WideCharToMultiByte(
            CodePage,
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
           CodePage,
           0x220u,
           TimeZoneInformation.DaylightName,
           -1,
           off_620FEE0C,
           63,
           0,
           &UsedDefaultChar)
      && !UsedDefaultChar )
    {
      off_620FEE0C[63] = 0;
      return;
    }
LABEL_41:
    *off_620FEE0C = 0;
    return;
  }
  if ( *v0 && (!dword_620FF23C || strcmp(v0, dword_620FF23C)) )
  {
    sub_620E95AE(dword_620FF23C);
    v2 = strlen(v1);
    v3 = (char *)malloc(v2 + 1);
    dword_620FF23C = v3;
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
      dword_620FED7C = v5;
      while ( 1 )
      {
        v6 = *v4;
        if ( *v4 != 43 && (v6 < 48 || v6 > 57) )
          break;
        ++v4;
      }
      if ( *v4 == 58 )
      {
        v5 = 60 * atol(++v4) + dword_620FED7C;
        dword_620FED7C = v5;
        while ( *v4 >= 48 && *v4 <= 57 )
          ++v4;
        if ( *v4 == 58 )
        {
          v5 = atol(++v4) + dword_620FED7C;
          dword_620FED7C = v5;
          while ( *v4 >= 48 && *v4 <= 57 )
            ++v4;
        }
      }
      if ( v8 )
        dword_620FED7C = -v5;
      v7 = *v4;
      dword_620FED80 = v7;
      if ( v7 )
      {
        strncpy(off_620FEE0C, v4, 3u);
        off_620FEE0C[3] = 0;
        return;
      }
      goto LABEL_41;
    }
  }
  _unlock(12);
}

/* ===== __isindst_0 ===== */
/* 620F51C8..620F5374  428 B */
BOOL __cdecl _isindst_0(_DWORD *a1)
{
  int v2; // eax
  int v3; // ecx
  int v4; // eax

  if ( !dword_620FED80 )
    return 0;
  v2 = a1[5];
  if ( v2 != dword_620FEE10 || v2 != dword_620FEE20 )
  {
    if ( dword_620FF188 )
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
  if ( dword_620FEE14 < dword_620FEE24 )
  {
    if ( v3 >= dword_620FEE14 && v3 <= dword_620FEE24 )
    {
      if ( v3 > dword_620FEE14 && v3 < dword_620FEE24 )
        return 1;
      goto LABEL_24;
    }
    return 0;
  }
  if ( v3 < dword_620FEE24 || v3 > dword_620FEE14 )
    return 1;
  if ( v3 > dword_620FEE24 && v3 < dword_620FEE14 )
    return 0;
LABEL_24:
  v4 = 1000 * (*a1 + 60 * (a1[1] + 60 * a1[2]));
  if ( v3 == dword_620FEE14 )
    return v4 >= dword_620FEE18;
  else
    return v4 < dword_620FEE28;
}

/* ===== _cvtdate ===== */
/* 620F5374..620F54B4  320 B */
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
      v12 = dword_620FEE60[a4];
    else
      v12 = dword_620FEE2C[a4];
    v13 = v12 + 1;
    v14 = (365 * a3 + ((a3 - 1) >> 2) + v12 + 1 - 25563) % 7;
    if ( v14 > a6 )
      v15 = a6 + 7 * a5 - v14 + v13;
    else
      v15 = v13 + a6 + 7 * a5 - v14 - 7;
    if ( a5 == 5 )
    {
      if ( v22 )
        v16 = dword_620FEE64[a4];
      else
        v16 = dword_620FEE30[a4];
      if ( v15 > v16 )
        v15 -= 7;
    }
  }
  else
  {
    if ( (a3 & 3) != 0 )
      v17 = dword_620FEE60[a4];
    else
      v17 = dword_620FEE2C[a4];
    v15 = a7 + v17;
  }
  if ( a1 == 1 )
  {
    dword_620FEE14 = v15;
    dword_620FEE10 = a3;
    result = a11 + 1000 * (a10 + 60 * (a9 + 60 * a8));
    dword_620FEE18 = result;
    return result;
  }
  dword_620FEE24 = v15;
  v19 = 1000 * (a10 + dword_620FED84 + 60 * (a9 + 60 * a8));
  v20 = a11 + v19 < 0;
  result = a11 + v19;
  dword_620FEE28 = result;
  if ( v20 )
  {
    result += 86400000;
    v21 = v15 - 1;
    dword_620FEE28 = result;
LABEL_24:
    dword_620FEE24 = v21;
    goto LABEL_25;
  }
  if ( result >= 86400000 )
  {
    result -= 86400000;
    v21 = v15 + 1;
    dword_620FEE28 = result;
    goto LABEL_24;
  }
LABEL_25:
  dword_620FEE20 = a3;
  return result;
}

/* ===== ___crtGetLocaleInfoW ===== */
/* 620F54B4..620F55C7  275 B */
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

  v5 = dword_620FF244;
  if ( !dword_620FF244 )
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
    dword_620FF244 = v10;
  }
  if ( v5 == 1 )
    return GetLocaleInfoW(Locale, LCType, lpLCData, cchData);
  if ( v5 != 2 )
    return 0;
  if ( !CodePage )
    CodePage = ::CodePage;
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
/* 620F55C7..620F56E5  286 B */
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

  v5 = dword_620FF248;
  if ( !dword_620FF248 )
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
    dword_620FF248 = v10;
  }
  if ( v5 == 2 )
    return GetLocaleInfoA(Locale, LCType, lpLCData, cchData);
  if ( v5 != 1 )
    return 0;
  if ( !CodePage )
    CodePage = ::CodePage;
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

/* ===== __allmul ===== */
/* 620F56F0..620F5724  52 B */
unsigned __int64 __stdcall _allmul(__int64 a1, __int64 a2)
{
  if ( HIDWORD(a1) | HIDWORD(a2) )
    return a1 * a2;
  else
    return (unsigned int)a2 * (unsigned __int64)(unsigned int)a1;
}

/* ===== _getenv ===== */
/* 620F5745..620F57C2  125 B */
char *__cdecl getenv(const char *VarName)
{
  const char **v1; // esi
  size_t v2; // edi

  v1 = (const char **)dword_620FEF18;
  if ( dword_6210060C )
  {
    if ( dword_620FEF18 || dword_620FEF20 && !__wtomb_environ() && (v1 = (const char **)dword_620FEF18) != 0 )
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
/* 620F57C2..620F5801  63 B */
int __cdecl _mbsnbicoll(const unsigned __int8 *Str1, const unsigned __int8 *Str2, size_t MaxCount)
{
  int v4; // eax

  if ( !MaxCount )
    return 0;
  v4 = __crtCompareStringA(dword_620FF4A4, 1u, (PCNZCH)Str1, MaxCount, (PCNZCH)Str2, MaxCount, dword_620FF27C);
  if ( v4 )
    return v4 - 2;
  else
    return 0x7FFFFFFF;
}

/* ===== ___wtomb_environ ===== */
/* 620F5801..620F586F  110 B */
int __wtomb_environ()
{
  int v0; // esi
  const WCHAR *v1; // eax
  size_t v2; // eax
  int v3; // ebp
  CHAR *v4; // eax
  char *Source; // [esp+10h] [ebp-4h]

  v0 = dword_620FEF20;
  v1 = *(const WCHAR **)dword_620FEF20;
  if ( !*(_DWORD *)dword_620FEF20 )
    return 0;
  while ( 1 )
  {
    v2 = WideCharToMultiByte(1u, 0, v1, -1, 0, 0, 0, 0);
    v3 = v2;
    if ( !v2 )
      break;
    v4 = (CHAR *)malloc(v2);
    Source = v4;
    if ( !v4 || !WideCharToMultiByte(1u, 0, *(LPCWCH *)v0, -1, v4, v3, 0, 0) )
      break;
    __crtsetenv(Source, 0);
    v1 = *(const WCHAR **)(v0 + 4);
    v0 += 4;
    if ( !v1 )
      return 0;
  }
  return -1;
}

/* ===== ___crtCompareStringA ===== */
/* 620F586F..620F5AEC  637 B */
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

  if ( !dword_620FF24C )
  {
    if ( CompareStringW(0, 0, &String2, 1, &String2, 1) )
    {
      dword_620FF24C = 1;
    }
    else
    {
      if ( !CompareStringA(0, 0, String1, 1, String1, 1) )
        return 0;
      dword_620FF24C = 2;
    }
  }
  v7 = cchCount1;
  if ( cchCount1 > 0 )
    v7 = strncnt_0(lpString1, cchCount1);
  if ( cchCount2 > 0 )
    cchCount2 = strncnt_0(lpString2, cchCount2);
  if ( dword_620FF24C == 2 )
    return CompareStringA(Locale, dwCmpFlags, lpString1, v7, lpString2, cchCount2);
  if ( dword_620FF24C == 1 )
  {
    if ( !CodePage )
      CodePage = ::CodePage;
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
/* 620F5AEC..620F5B17  43 B */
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
/* 620F5B17..620F5C9E  391 B */
int __cdecl __crtsetenv(char *Source, int a2)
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

  if ( !Source )
    return -1;
  v2 = _mbschr((const unsigned __int8 *)Source, 0x3Du);
  v3 = v2;
  v19 = v2;
  if ( !v2 || Source == (char *)v2 )
    return -1;
  v4 = dword_620FEF18;
  v5 = v3[1] == 0;
  if ( dword_620FEF18 == (LPVOID)dword_620FEF1C )
  {
    v4 = (void *)copy_environ(dword_620FEF18);
    dword_620FEF18 = v4;
  }
  if ( !v4 )
  {
    if ( a2 && dword_620FEF20 )
    {
      if ( __wtomb_environ() )
        return -1;
    }
    else
    {
      if ( v5 )
        return 0;
      v7 = malloc(4u);
      dword_620FEF18 = v7;
      if ( !v7 )
        return -1;
      *v7 = 0;
      if ( !dword_620FEF20 )
      {
        v8 = malloc(4u);
        dword_620FEF20 = (int)v8;
        if ( !v8 )
          return -1;
        *v8 = 0;
      }
    }
  }
  v9 = dword_620FEF18;
  lpMem = dword_620FEF18;
  v10 = findenv((unsigned __int8 *)Source, v3 - (unsigned __int8 *)Source);
  v11 = v10;
  if ( v10 >= 0 && *v9 )
  {
    if ( !v5 )
    {
      v9[v10] = Source;
      goto LABEL_31;
    }
    v18 = (void *)v9[v10];
    v12 = &v9[v10];
    sub_620E95AE(v18);
    while ( *v12 )
    {
      ++v11;
      *v12 = v12[1];
      ++v12;
    }
    v13 = sub_620EB454(lpMem, 4 * v11);
    if ( !v13 )
    {
LABEL_31:
      if ( a2 )
      {
        v14 = strlen(Source);
        v15 = (char *)malloc(v14 + 2);
        v16 = v15;
        if ( v15 )
        {
          strcpy(v15, Source);
          v17 = &v19[v16 - Source];
          *v17 = 0;
          SetEnvironmentVariableA(v16, !v5 ? (LPCSTR)v17 + 1 : 0);
          sub_620E95AE(v16);
        }
      }
      return 0;
    }
LABEL_30:
    dword_620FEF18 = v13;
    goto LABEL_31;
  }
  if ( !v5 )
  {
    if ( v10 < 0 )
      v11 = -v10;
    v13 = sub_620EB454(v9, 4 * v11 + 8);
    if ( !v13 )
      return -1;
    *((_DWORD *)v13 + v11) = Source;
    *((_DWORD *)v13 + v11 + 1) = 0;
    goto LABEL_30;
  }
  return 0;
}

/* ===== _findenv ===== */
/* 620F5C9E..620F5CF6  88 B */
int __cdecl findenv(unsigned __int8 *Str1, size_t MaxCount)
{
  char *v2; // esi
  const unsigned __int8 *v3; // eax
  char v4; // al

  v2 = (char *)dword_620FEF18;
  v3 = *(const unsigned __int8 **)dword_620FEF18;
  if ( !*(_DWORD *)dword_620FEF18 )
    return -((v2 - (_BYTE *)dword_620FEF18) >> 2);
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
      return -((v2 - (_BYTE *)dword_620FEF18) >> 2);
  }
  return (v2 - (_BYTE *)dword_620FEF18) >> 2;
}

/* ===== _copy_environ ===== */
/* 620F5CF6..620F5D5D  103 B */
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
/* 620F5D5D..620F5DF4  151 B */
unsigned __int8 *__cdecl _mbschr(const unsigned __int8 *Str, unsigned int C)
{
  const unsigned __int8 *i; // esi
  unsigned __int16 v4; // bx
  unsigned __int8 v5; // al

  if ( !dword_620FF28C )
    return (unsigned __int8 *)strchr((const char *)Str, C);
  _lock(25);
  for ( i = Str; ; ++i )
  {
    v4 = *i;
    if ( !*i )
      break;
    if ( (byte_620FF3A1[(unsigned __int8)v4] & 4) != 0 )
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
/* 620F5DF4..620F5E1F  43 B */
char *__cdecl _strdup(const char *Source)
{
  size_t v1; // eax
  char *v2; // eax

  if ( Source && (v1 = strlen(Source), (v2 = (char *)malloc(v1 + 1)) != 0) )
    return strcpy(v2, Source);
  else
    return 0;
}

/* ===== ??0_Lockit@std@@QAE@XZ ===== */
/* 620F5E1F..620F5EBB  156 B */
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
      atexit(loc_620F5E9D);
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
/* 620F5EBB..620F5ED0  21 B */
void __thiscall std::_Lockit::~_Lockit(std::_Lockit *this)
{
  if ( Target == 2 )
    LeaveCriticalSection(&CriticalSection);
}

/* ===== Direct3DCreate8 ===== */
/* 620F5ED0..620F5ED6  6 B */
// attributes: thunk
int __stdcall Direct3DCreate8(int a1)
{
  return __imp_Direct3DCreate8(a1);
}

/* ===== RtlUnwind ===== */
/* 620F5ED6..620F5EDC  6 B */
// attributes: thunk
void __stdcall RtlUnwind(PVOID TargetFrame, PVOID TargetIp, PEXCEPTION_RECORD ExceptionRecord, PVOID ReturnValue)
{
  __imp_RtlUnwind(TargetFrame, TargetIp, ExceptionRecord, ReturnValue);
}

/* ===== HeapFree ===== */
/* 620F5EDC..620F5EE2  6 B */
// attributes: thunk
BOOL __stdcall HeapFree(HANDLE hHeap, DWORD dwFlags, LPVOID lpMem)
{
  return __imp_HeapFree(hHeap, dwFlags, lpMem);
}

/* ===== HeapAlloc ===== */
/* 620F5EE2..620F5EE8  6 B */
// attributes: thunk
LPVOID __stdcall HeapAlloc(HANDLE hHeap, DWORD dwFlags, SIZE_T dwBytes)
{
  return __imp_HeapAlloc(hHeap, dwFlags, dwBytes);
}

/* ===== GetCommandLineA ===== */
/* 620F5EE8..620F5EEE  6 B */
// attributes: thunk
LPSTR __stdcall GetCommandLineA()
{
  return __imp_GetCommandLineA();
}

/* ===== GetVersion ===== */
/* 620F5EEE..620F5EF4  6 B */
// attributes: thunk
DWORD __stdcall GetVersion()
{
  return __imp_GetVersion();
}

/* ===== GetProcAddress ===== */
/* 620F5EF4..620F5EFA  6 B */
// attributes: thunk
FARPROC __stdcall GetProcAddress(HMODULE hModule, LPCSTR lpProcName)
{
  return __imp_GetProcAddress(hModule, lpProcName);
}

/* ===== GetModuleHandleA ===== */
/* 620F5EFA..620F5F00  6 B */
// attributes: thunk
HMODULE __stdcall GetModuleHandleA(LPCSTR lpModuleName)
{
  return __imp_GetModuleHandleA(lpModuleName);
}

/* ===== GetCurrentThreadId_0 ===== */
/* 620F5F00..620F5F06  6 B */
// attributes: thunk
DWORD __stdcall GetCurrentThreadId_0()
{
  return GetCurrentThreadId();
}

/* ===== TlsSetValue ===== */
/* 620F5F06..620F5F0C  6 B */
// attributes: thunk
BOOL __stdcall TlsSetValue(DWORD dwTlsIndex, LPVOID lpTlsValue)
{
  return __imp_TlsSetValue(dwTlsIndex, lpTlsValue);
}

/* ===== TlsAlloc ===== */
/* 620F5F0C..620F5F12  6 B */
// attributes: thunk
DWORD __stdcall TlsAlloc()
{
  return __imp_TlsAlloc();
}

/* ===== TlsFree ===== */
/* 620F5F12..620F5F18  6 B */
// attributes: thunk
BOOL __stdcall TlsFree(DWORD dwTlsIndex)
{
  return __imp_TlsFree(dwTlsIndex);
}

/* ===== SetLastError ===== */
/* 620F5F18..620F5F1E  6 B */
// attributes: thunk
void __stdcall SetLastError(DWORD dwErrCode)
{
  __imp_SetLastError(dwErrCode);
}

/* ===== TlsGetValue ===== */
/* 620F5F1E..620F5F24  6 B */
// attributes: thunk
LPVOID __stdcall TlsGetValue(DWORD dwTlsIndex)
{
  return __imp_TlsGetValue(dwTlsIndex);
}

/* ===== GetLastError ===== */
/* 620F5F24..620F5F2A  6 B */
// attributes: thunk
DWORD __stdcall GetLastError()
{
  return __imp_GetLastError();
}

/* ===== GetCurrentThread_0 ===== */
/* 620F5F2A..620F5F30  6 B */
// attributes: thunk
HANDLE __stdcall GetCurrentThread_0()
{
  return GetCurrentThread();
}

/* ===== ExitProcess ===== */
/* 620F5F30..620F5F36  6 B */
// attributes: thunk
void __stdcall __noreturn ExitProcess(UINT uExitCode)
{
  __imp_ExitProcess(uExitCode);
}

/* ===== TerminateProcess ===== */
/* 620F5F36..620F5F3C  6 B */
// attributes: thunk
BOOL __stdcall TerminateProcess(HANDLE hProcess, UINT uExitCode)
{
  return __imp_TerminateProcess(hProcess, uExitCode);
}

/* ===== GetCurrentProcess ===== */
/* 620F5F3C..620F5F42  6 B */
// attributes: thunk
HANDLE __stdcall GetCurrentProcess()
{
  return __imp_GetCurrentProcess();
}

/* ===== HeapReAlloc ===== */
/* 620F5F42..620F5F48  6 B */
// attributes: thunk
LPVOID __stdcall HeapReAlloc(HANDLE hHeap, DWORD dwFlags, LPVOID lpMem, SIZE_T dwBytes)
{
  return __imp_HeapReAlloc(hHeap, dwFlags, lpMem, dwBytes);
}

/* ===== HeapSize ===== */
/* 620F5F48..620F5F4E  6 B */
// attributes: thunk
SIZE_T __stdcall HeapSize(HANDLE hHeap, DWORD dwFlags, LPCVOID lpMem)
{
  return __imp_HeapSize(hHeap, dwFlags, lpMem);
}

/* ===== GetEnvironmentVariableA ===== */
/* 620F5F4E..620F5F54  6 B */
// attributes: thunk
DWORD __stdcall GetEnvironmentVariableA(LPCSTR lpName, LPSTR lpBuffer, DWORD nSize)
{
  return __imp_GetEnvironmentVariableA(lpName, lpBuffer, nSize);
}

/* ===== HeapDestroy ===== */
/* 620F5F54..620F5F5A  6 B */
// attributes: thunk
BOOL __stdcall HeapDestroy(HANDLE hHeap)
{
  return __imp_HeapDestroy(hHeap);
}

/* ===== HeapCreate ===== */
/* 620F5F5A..620F5F60  6 B */
// attributes: thunk
HANDLE __stdcall HeapCreate(DWORD flOptions, SIZE_T dwInitialSize, SIZE_T dwMaximumSize)
{
  return __imp_HeapCreate(flOptions, dwInitialSize, dwMaximumSize);
}

/* ===== VirtualFree ===== */
/* 620F5F60..620F5F66  6 B */
// attributes: thunk
BOOL __stdcall VirtualFree(LPVOID lpAddress, SIZE_T dwSize, DWORD dwFreeType)
{
  return __imp_VirtualFree(lpAddress, dwSize, dwFreeType);
}

/* ===== VirtualAlloc ===== */
/* 620F5F66..620F5F6C  6 B */
// attributes: thunk
LPVOID __stdcall VirtualAlloc(LPVOID lpAddress, SIZE_T dwSize, DWORD flAllocationType, DWORD flProtect)
{
  return __imp_VirtualAlloc(lpAddress, dwSize, flAllocationType, flProtect);
}

/* ===== IsBadWritePtr ===== */
/* 620F5F6C..620F5F72  6 B */
// attributes: thunk
BOOL __stdcall IsBadWritePtr(LPVOID lp, UINT_PTR ucb)
{
  return __imp_IsBadWritePtr(lp, ucb);
}

/* ===== FatalAppExitA ===== */
/* 620F5F72..620F5F78  6 B */
// attributes: thunk
void __stdcall __noreturn FatalAppExitA(UINT uAction, LPCSTR lpMessageText)
{
  __imp_FatalAppExitA(uAction, lpMessageText);
}

/* ===== SetHandleCount ===== */
/* 620F5F78..620F5F7E  6 B */
// attributes: thunk
UINT __stdcall SetHandleCount(UINT uNumber)
{
  return __imp_SetHandleCount(uNumber);
}

/* ===== GetStdHandle ===== */
/* 620F5F7E..620F5F84  6 B */
// attributes: thunk
HANDLE __stdcall GetStdHandle(DWORD nStdHandle)
{
  return __imp_GetStdHandle(nStdHandle);
}

/* ===== GetFileType ===== */
/* 620F5F84..620F5F8A  6 B */
// attributes: thunk
DWORD __stdcall GetFileType(HANDLE hFile)
{
  return __imp_GetFileType(hFile);
}

/* ===== GetStartupInfoA ===== */
/* 620F5F8A..620F5F90  6 B */
// attributes: thunk
void __stdcall GetStartupInfoA(LPSTARTUPINFOA lpStartupInfo)
{
  __imp_GetStartupInfoA(lpStartupInfo);
}

/* ===== FreeEnvironmentStringsA ===== */
/* 620F5F90..620F5F96  6 B */
// attributes: thunk
BOOL __stdcall FreeEnvironmentStringsA(LPCH penv)
{
  return __imp_FreeEnvironmentStringsA(penv);
}

/* ===== FreeEnvironmentStringsW ===== */
/* 620F5F96..620F5F9C  6 B */
// attributes: thunk
BOOL __stdcall FreeEnvironmentStringsW(LPWCH penv)
{
  return __imp_FreeEnvironmentStringsW(penv);
}

/* ===== WideCharToMultiByte ===== */
/* 620F5F9C..620F5FA2  6 B */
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
/* 620F5FA2..620F5FA8  6 B */
// attributes: thunk
LPCH __stdcall GetEnvironmentStrings()
{
  return __imp_GetEnvironmentStrings();
}

/* ===== GetEnvironmentStringsW ===== */
/* 620F5FA8..620F5FAE  6 B */
// attributes: thunk
LPWCH __stdcall GetEnvironmentStringsW()
{
  return __imp_GetEnvironmentStringsW();
}

/* ===== WriteFile ===== */
/* 620F5FAE..620F5FB4  6 B */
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

/* ===== InterlockedDecrement ===== */
/* 620F5FB4..620F5FBA  6 B */
// attributes: thunk
LONG __stdcall InterlockedDecrement(volatile LONG *lpAddend)
{
  return __imp_InterlockedDecrement(lpAddend);
}

/* ===== InterlockedIncrement ===== */
/* 620F5FBA..620F5FC0  6 B */
// attributes: thunk
LONG __stdcall InterlockedIncrement(volatile LONG *lpAddend)
{
  return __imp_InterlockedIncrement(lpAddend);
}

/* ===== SetUnhandledExceptionFilter ===== */
/* 620F5FC0..620F5FC6  6 B */
// attributes: thunk
LPTOP_LEVEL_EXCEPTION_FILTER __stdcall SetUnhandledExceptionFilter(LPTOP_LEVEL_EXCEPTION_FILTER lpTopLevelExceptionFilter)
{
  return __imp_SetUnhandledExceptionFilter(lpTopLevelExceptionFilter);
}

/* ===== IsBadReadPtr ===== */
/* 620F5FC6..620F5FCC  6 B */
// attributes: thunk
BOOL __stdcall IsBadReadPtr(const void *lp, UINT_PTR ucb)
{
  return __imp_IsBadReadPtr(lp, ucb);
}

/* ===== IsBadCodePtr ===== */
/* 620F5FCC..620F5FD2  6 B */
// attributes: thunk
BOOL __stdcall IsBadCodePtr(FARPROC lpfn)
{
  return __imp_IsBadCodePtr(lpfn);
}

/* ===== UnhandledExceptionFilter ===== */
/* 620F5FD2..620F5FD8  6 B */
// attributes: thunk
LONG __stdcall UnhandledExceptionFilter(struct _EXCEPTION_POINTERS *ExceptionInfo)
{
  return __imp_UnhandledExceptionFilter(ExceptionInfo);
}

/* ===== SetFilePointer ===== */
/* 620F5FD8..620F5FDE  6 B */
// attributes: thunk
DWORD __stdcall SetFilePointer(HANDLE hFile, LONG lDistanceToMove, PLONG lpDistanceToMoveHigh, DWORD dwMoveMethod)
{
  return __imp_SetFilePointer(hFile, lDistanceToMove, lpDistanceToMoveHigh, dwMoveMethod);
}

/* ===== GetCPInfo ===== */
/* 620F5FDE..620F5FE4  6 B */
// attributes: thunk
BOOL __stdcall GetCPInfo(UINT CodePage, LPCPINFO lpCPInfo)
{
  return __imp_GetCPInfo(CodePage, lpCPInfo);
}

/* ===== GetACP ===== */
/* 620F5FE4..620F5FEA  6 B */
// attributes: thunk
UINT __stdcall GetACP()
{
  return __imp_GetACP();
}

/* ===== GetOEMCP ===== */
/* 620F5FEA..620F5FF0  6 B */
// attributes: thunk
UINT __stdcall GetOEMCP()
{
  return __imp_GetOEMCP();
}

/* ===== LoadLibraryA ===== */
/* 620F5FF0..620F5FF6  6 B */
// attributes: thunk
HMODULE __stdcall LoadLibraryA(LPCSTR lpLibFileName)
{
  return __imp_LoadLibraryA(lpLibFileName);
}

/* ===== SetConsoleCtrlHandler ===== */
/* 620F5FF6..620F5FFC  6 B */
// attributes: thunk
BOOL __stdcall SetConsoleCtrlHandler(PHANDLER_ROUTINE HandlerRoutine, BOOL Add)
{
  return __imp_SetConsoleCtrlHandler(HandlerRoutine, Add);
}

/* ===== MultiByteToWideChar ===== */
/* 620F5FFC..620F6002  6 B */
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
/* 620F6002..620F6008  6 B */
// attributes: thunk
BOOL __stdcall GetStringTypeA(LCID Locale, DWORD dwInfoType, LPCSTR lpSrcStr, int cchSrc, LPWORD lpCharType)
{
  return __imp_GetStringTypeA(Locale, dwInfoType, lpSrcStr, cchSrc, lpCharType);
}

/* ===== GetStringTypeW ===== */
/* 620F6008..620F600E  6 B */
// attributes: thunk
BOOL __stdcall GetStringTypeW(DWORD dwInfoType, LPCWCH lpSrcStr, int cchSrc, LPWORD lpCharType)
{
  return __imp_GetStringTypeW(dwInfoType, lpSrcStr, cchSrc, lpCharType);
}

/* ===== Sleep ===== */
/* 620F600E..620F6014  6 B */
// attributes: thunk
void __stdcall Sleep(DWORD dwMilliseconds)
{
  __imp_Sleep(dwMilliseconds);
}

/* ===== LCMapStringA ===== */
/* 620F6014..620F601A  6 B */
// attributes: thunk
int __stdcall LCMapStringA(LCID Locale, DWORD dwMapFlags, LPCSTR lpSrcStr, int cchSrc, LPSTR lpDestStr, int cchDest)
{
  return __imp_LCMapStringA(Locale, dwMapFlags, lpSrcStr, cchSrc, lpDestStr, cchDest);
}

/* ===== LCMapStringW ===== */
/* 620F601A..620F6020  6 B */
// attributes: thunk
int __stdcall LCMapStringW(LCID Locale, DWORD dwMapFlags, LPCWSTR lpSrcStr, int cchSrc, LPWSTR lpDestStr, int cchDest)
{
  return __imp_LCMapStringW(Locale, dwMapFlags, lpSrcStr, cchSrc, lpDestStr, cchDest);
}

/* ===== SetStdHandle ===== */
/* 620F6020..620F6026  6 B */
// attributes: thunk
BOOL __stdcall SetStdHandle(DWORD nStdHandle, HANDLE hHandle)
{
  return __imp_SetStdHandle(nStdHandle, hHandle);
}

/* ===== IsValidLocale ===== */
/* 620F6026..620F602C  6 B */
// attributes: thunk
BOOL __stdcall IsValidLocale(LCID Locale, DWORD dwFlags)
{
  return __imp_IsValidLocale(Locale, dwFlags);
}

/* ===== IsValidCodePage ===== */
/* 620F602C..620F6032  6 B */
// attributes: thunk
BOOL __stdcall IsValidCodePage(UINT CodePage)
{
  return __imp_IsValidCodePage(CodePage);
}

/* ===== GetLocaleInfoA ===== */
/* 620F6032..620F6038  6 B */
// attributes: thunk
int __stdcall GetLocaleInfoA(LCID Locale, LCTYPE LCType, LPSTR lpLCData, int cchData)
{
  return __imp_GetLocaleInfoA(Locale, LCType, lpLCData, cchData);
}

/* ===== EnumSystemLocalesA ===== */
/* 620F6038..620F603E  6 B */
// attributes: thunk
BOOL __stdcall EnumSystemLocalesA(LOCALE_ENUMPROCA lpLocaleEnumProc, DWORD dwFlags)
{
  return __imp_EnumSystemLocalesA(lpLocaleEnumProc, dwFlags);
}

/* ===== GetUserDefaultLCID ===== */
/* 620F603E..620F6044  6 B */
// attributes: thunk
LCID __stdcall GetUserDefaultLCID()
{
  return __imp_GetUserDefaultLCID();
}

/* ===== FlushFileBuffers ===== */
/* 620F6044..620F604A  6 B */
// attributes: thunk
BOOL __stdcall FlushFileBuffers(HANDLE hFile)
{
  return __imp_FlushFileBuffers(hFile);
}

/* ===== CloseHandle ===== */
/* 620F604A..620F6050  6 B */
// attributes: thunk
BOOL __stdcall CloseHandle(HANDLE hObject)
{
  return __imp_CloseHandle(hObject);
}

/* ===== GetTimeZoneInformation ===== */
/* 620F6050..620F6056  6 B */
// attributes: thunk
DWORD __stdcall GetTimeZoneInformation(LPTIME_ZONE_INFORMATION lpTimeZoneInformation)
{
  return __imp_GetTimeZoneInformation(lpTimeZoneInformation);
}

/* ===== GetLocaleInfoW ===== */
/* 620F6056..620F605C  6 B */
// attributes: thunk
int __stdcall GetLocaleInfoW(LCID Locale, LCTYPE LCType, LPWSTR lpLCData, int cchData)
{
  return __imp_GetLocaleInfoW(Locale, LCType, lpLCData, cchData);
}

/* ===== CompareStringA ===== */
/* 620F605C..620F6062  6 B */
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
/* 620F6062..620F6068  6 B */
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
/* 620F6068..620F606E  6 B */
// attributes: thunk
BOOL __stdcall SetEnvironmentVariableA(LPCSTR lpName, LPCSTR lpValue)
{
  return __imp_SetEnvironmentVariableA(lpName, lpValue);
}

/* ===== InterlockedExchange ===== */
/* 620F606E..620F6074  6 B */
// attributes: thunk
LONG __stdcall InterlockedExchange(volatile LONG *Target, LONG Value)
{
  return __imp_InterlockedExchange(Target, Value);
}
