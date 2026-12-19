module Main where

import Iris.Effect (getService)

newtype Primary = Primary Int

newtype Replica = Replica Int

visible :: Record (database :: Primary, database :: Replica) -> Primary
visible = getService

shadowed :: Record (database :: Primary, database :: Replica) -> Replica
shadowed = getService

repeated :: Record (database :: Primary, database :: Primary) -> Primary
repeated = getService
