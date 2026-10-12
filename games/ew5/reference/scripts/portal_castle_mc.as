package
{
   import Game.System.GameObject.Character.ZBuildPortal;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5463")]
   public dynamic class portal_castle_mc extends ZBuildPortal
   {
      
      public function portal_castle_mc()
      {
         super();
         addFrameScript(4,this.frame5,9,this.frame10,31,this.frame32);
      }
      
      internal function frame5() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame10() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame32() : *
      {
         stop();
      }
   }
}

