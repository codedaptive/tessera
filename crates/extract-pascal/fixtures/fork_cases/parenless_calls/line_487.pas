unit Unit1;

interface

type
  TBox<T: class> = class
  public
    procedure Clear;
    procedure Reset;
  end;

  TOther = class
  public
    procedure Clear;
    procedure Reset;
  end;

implementation

procedure TOther.Clear; begin end;
procedure TOther.Reset; begin end;
procedure TBox<T>.Clear; begin end;

procedure TBox<T>.Reset;
begin
  Clear;
end;

end.
