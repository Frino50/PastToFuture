package
{
   import Game.System.GameObject.Character.ZBuildCastle;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5540")]
   public dynamic class castle_enemy_mc extends ZBuildCastle
   {
      
      public function castle_enemy_mc()
      {
         super();
         addFrameScript(12,this.frame13,44,this.frame45,66,this.frame67);
      }
      
      internal function frame13() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame45() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame67() : *
      {
         stop();
      }
   }
}

