unit Base;

interface

type
  TSearchEvent = procedure(Sender: TObject; const Text: string) of object;

  TBaseTree = class
  private
    FOnSearch: TSearchEvent;
  public
    function Ready: Boolean;
    property OnSearch: TSearchEvent read FOnSearch write FOnSearch;
  end;

implementation

function TBaseTree.Ready: Boolean; begin Result := True; end;

end.
