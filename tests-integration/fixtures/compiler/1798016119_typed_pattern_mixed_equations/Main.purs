module Main where

import Prelude

annotatedFirst (items :: forall a. Array a) 0 = show (items <> [ 1 ])
annotatedFirst rest _ = case rest of
  (items :: forall a. Array a) -> show (items <> [ 1 ]) <> show (items <> [ "text" ])

annotatedLast rest 0 = case rest of
  (items :: forall a. Array a) -> show (items <> [ 1 ]) <> show (items <> [ "text" ])
annotatedLast (items :: forall a. Array a) _ = show (items <> [ 1 ])

results :: Array String
results = [ annotatedFirst [] 0, annotatedFirst [] 1, annotatedLast [] 1, annotatedLast [] 0 ]
