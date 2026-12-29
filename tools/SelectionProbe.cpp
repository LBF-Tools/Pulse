// Standalone UI Automation client for the selected, filtered fixture row.
#include <cstdio>
#include <cwchar>
#include <ole2.h>
#include <uiautomation.h>
#include <windows.h>
#include <wrl/client.h>
using Microsoft::WRL::ComPtr;
#define OK(call)                                                                                                       \
    do                                                                                                                 \
    {                                                                                                                  \
        HRESULT hr = (call);                                                                                           \
        if (FAILED(hr))                                                                                                \
        {                                                                                                              \
            printf("UIA error at line %d: %08x\n", __LINE__, (unsigned)hr);                                            \
            return 1;                                                                                                  \
        }                                                                                                              \
    } while (false)
int probe(HWND list, const wchar_t *expectedName)
{
    ComPtr<IUIAutomation> u;
    OK(CoCreateInstance(__uuidof(CUIAutomation), nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&u)));
    ComPtr<IUIAutomationElement> table;
    OK(u->ElementFromHandle(list, &table));
    CONTROLTYPEID t = 0;
    OK(table->get_CurrentControlType(&t));
    printf("Process table control type %d\n", t);
    ComPtr<IUIAutomationSelectionPattern> selection;
    OK(table->GetCurrentPatternAs(UIA_SelectionPatternId, IID_PPV_ARGS(&selection)));
    if (!selection)
    {
        puts("No selection pattern");
        return 2;
    }
    ComPtr<IUIAutomationElementArray> rows;
    OK(selection->GetCurrentSelection(&rows));
    int n = 0;
    OK(rows->get_Length(&n));
    printf("Selected items %d\n", n);
    if (n != 1)
        return 3;
    ComPtr<IUIAutomationElement> row;
    OK(rows->GetElement(0, &row));
    BSTR name = nullptr;
    OK(row->get_CurrentName(&name));
    bool match = name && _wcsicmp(name, expectedName) == 0;
    SysFreeString(name);
    if (!match)
        return 4;
    DWORD pid = 0;
    GetWindowThreadProcessId(list, &pid);
    WCHAR expected[32];
    swprintf_s(expected, L"%lu", pid);
    VARIANT value;
    VariantInit(&value);
    value.vt = VT_BSTR;
    value.bstrVal = SysAllocString(expected);
    ComPtr<IUIAutomationCondition> byPid;
    HRESULT created = u->CreatePropertyCondition(UIA_NamePropertyId, value, &byPid);
    VariantClear(&value);
    OK(created);
    ComPtr<IUIAutomationElement> cell;
    OK(row->FindFirst(TreeScope_Descendants, byPid.Get(), &cell));
    if (!cell)
    {
        puts("Process name confirmed, no PID cell exposed");
        return 5;
    }
    puts("PASS native UI Automation selection, process name and exact PID cell.");
    return 0;
}
int wmain(int argc, wchar_t **argv)
{
    if (argc != 3)
        return 6;
    auto id = wcstoul(argv[1], nullptr, 10);
    HWND w = nullptr;
    while ((w = FindWindowExW(nullptr, w, L"Pulse.TaskManager.Window", nullptr)) != nullptr)
    {
        DWORD owner = 0;
        GetWindowThreadProcessId(w, &owner);
        if (owner != id)
            continue;
        HWND list = GetDlgItem(w, 11);
        if (!list || SendMessageW(list, 0x1004, 0, 0) != 1)
            return 7;
        OK(CoInitializeEx(nullptr, COINIT_MULTITHREADED));
        int result = probe(list, argv[2]);
        CoUninitialize();
        return result;
    }
    return 8;
}
