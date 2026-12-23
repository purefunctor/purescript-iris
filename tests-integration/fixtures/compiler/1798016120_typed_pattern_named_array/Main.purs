module Main where

import Prelude

none :: forall a. Array a
none = []

specific :: (forall a. Array a) -> String
specific (items@[] :: forall a. Array a) = show (items <> [ 1 ])
specific _ = "other"

annotated :: (forall a. Array a) -> String
annotated (items@[] :: forall a. Array a) =
  let (empty :: forall a. Array a) = items
  in show (empty <> [ 1 ])
annotated _ = "other"

repeated :: String
repeated
  | items@[] <- none = show (items <> [ 1 ]) <> case items of
      (empty :: forall a. Array a) -> show (empty <> [ "text" ])
  | true = "other"

results :: Array String
results = [ specific [], annotated [], repeated ]
