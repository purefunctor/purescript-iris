module Main (shared, separate, replica, keyed) where

import Prelude

import Control.Parallel.Class (parallel, sequential)
import Finance (Finance(..))
import Finance as Finance
import Inventory (Inventory(..))
import Inventory as Inventory
import Iris.Effect.Build (Build)
import Iris.Effect.Build as Build
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Unique (Key, unique)

checkout :: Build () String Inventory -> Eff () String { first :: Int, second :: Int }
checkout inventory =
  let
    application = sequential ado
      finance <- parallel Finance.production
      stock <- parallel inventory
      in { finance, stock }
  in
    Build.run application do
      Finance first <- Eff.service @Finance
      Inventory second <- Eff.service @Inventory
      pure { first, second }

shared = checkout Inventory.production

separate = checkout (Build.fresh Inventory.production)

replica = checkout Inventory.replica

key :: Key Int
key = unique

keyed :: Eff () String Int
keyed = Build.run dependencies (Eff.service @Int)
  where
  dependencies = do
    first <- Build.sharedKeyed key (pure 7)
    second <- Build.sharedKeyed key (pure 9)
    pure { result: first * 10 + second }
