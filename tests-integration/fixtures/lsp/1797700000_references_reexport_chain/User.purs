module User where

import Outer as O

useChained = O.chained

useShape :: O.Shape
useShape = O.Circle

useSize :: forall a. O.Sized a => a -> Int
useSize = O.size

useOperator = 1 O.+++ 2
