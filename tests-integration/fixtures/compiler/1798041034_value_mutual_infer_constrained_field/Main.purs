module Main where

import Prelude

renderer :: { render :: forall a. Show a => a -> String }
renderer = { render: \value -> show value }

make n = renderer
  where
  ignored = call n

call n = (make n).render 1

callFirst n = (makeSecond n).render 1

makeSecond n = renderer
  where
  ignored = callFirst n
