package
{
   import Game.System.GameObject.Character.ZBuildAltar;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5621")]
   public dynamic class altar_player_mc extends ZBuildAltar
   {
      
      public function altar_player_mc()
      {
         super();
         addFrameScript(31,this.frame32,55,this.frame56,77,this.frame78);
      }
      
      internal function frame32() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame56() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame78() : *
      {
         stop();
      }
   }
}

