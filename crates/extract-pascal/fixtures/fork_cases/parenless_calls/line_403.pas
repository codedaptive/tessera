unit Unit1;

interface

type
  TNotify = procedure of object;

  TButton = class
  public
    OnClick: TNotify;
    procedure Click;
  end;

  TItem = class
  public
    constructor Create(AOwner: TObject);
  end;

  TForm1 = class
  private
    FButton: TButton;
    procedure ButtonClick;
    procedure Register(Handler: TNotify);
    function Title: string;
    function Compare(A, B: Integer): Integer;
    procedure Sort(Fn: TCompare);
  public
    procedure Setup;
    procedure SetupWith;
  end;

implementation

constructor TItem.Create(AOwner: TObject); begin end;
procedure TButton.Click; begin end;
procedure TForm1.ButtonClick; begin end;
procedure TForm1.Register(Handler: TNotify); begin end;
function TForm1.Title: string; begin Result := ''; end;
function TForm1.Compare(A, B: Integer): Integer; begin Result := A - B; end;
procedure TForm1.Sort(Fn: TCompare); begin end;

procedure TForm1.Setup;
var
  Item: TObject;
begin
  FButton.OnClick := ButtonClick;
  Register(ButtonClick);
  // A function that needs arguments, written without them, is its pointer.
  Sort(Compare);
  // A constructor written without the arguments it needs is an inherited
  // one outside the project, TObject.Create.
  Item := TItem.Create;
end;

procedure TForm1.SetupWith;
var
  S: string;
begin
  with FButton do
  begin
    Click;
    OnClick := ButtonClick;
    S := Title;
  end;
end;

end.
