unit Base;

interface

type
  TBase = class
  protected
    FReady: Boolean;
  public
    property Ready: Boolean read FReady;
  end;

implementation

end.
