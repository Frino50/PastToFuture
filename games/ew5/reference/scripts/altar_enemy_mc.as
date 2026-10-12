package
{
   import Game.System.GameObject.Character.ZBuildAltar;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5585")]
   public dynamic class altar_enemy_mc extends ZBuildAltar
   {
      
      public function altar_enemy_mc()
      {
         super();
         addFrameScript(0,this.frame1,21,this.frame22,45,this.frame46,67,this.frame68);
      }
      
      internal function frame1() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame22() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame46() : *
      {
         gotoAndPlay(20);
      }
      
      internal function frame68() : *
      {
         stop();
      }
   }
}

