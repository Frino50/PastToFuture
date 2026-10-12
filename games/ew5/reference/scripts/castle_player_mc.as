package
{
   import Game.System.GameObject.Character.ZBuildCastle;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5561")]
   public dynamic class castle_player_mc extends ZBuildCastle
   {
      
      public function castle_player_mc()
      {
         super();
         addFrameScript(25,this.frame26,44,this.frame45,66,this.frame67);
      }
      
      internal function frame26() : *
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

