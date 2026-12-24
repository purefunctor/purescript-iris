module Main where

import Prelude

same :: forall a. a -> a -> a
same value _ = value

advance count = render count (same count count)

render count value = if count == 0 then show value else advance (count - 1)

advanceLocal count = renderLocal count (same count count)

renderLocal count value = if count == 0 then local true else advanceLocal (count - 1)
  where
  local :: forall b. Show b => b -> String
  local other = show other <> show [ value ]

annotated :: Int -> String
annotated count = if count == 0 then "done" else show (inferred (count - 1))

inferred count = if annotated count == "done" then 0 else count
