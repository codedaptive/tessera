unit Unit1;

interface

type
  TNotify = procedure(Sender: TObject) of object;

  TButton = class
  public
    OnClick: TNotify;
  end;

  TForm1 = class
  private
    btnOK: TButton;
  public
    procedure btnOKClick(Sender: TObject);
    procedure Setup;
    function Check: Integer;
  end;

function ERR_get_error: Cardinal; cdecl;
function mach_absolute_time: UInt64; cdecl;

implementation

function ERR_get_error: Cardinal; cdecl;
begin
  Result := 0;
end;

function mach_absolute_time: UInt64; cdecl;
begin
  Result := 0;
end;

procedure TForm1.btnOKClick(Sender: TObject);
begin
end;

procedure TForm1.Setup;
begin
  btnOK.OnClick := btnOKClick;
end;

function TForm1.Check: Integer;
begin
  Result := ERR_get_error + mach_absolute_time;
end;

end.
