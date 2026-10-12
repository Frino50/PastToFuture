package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Taurus extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Taurus()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         remove();
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:String = "unit", param6:String = "ally") : *
      {
         setup(this,param1,param2,param3,param4,param5,param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(isPaused() == false)
         {
            if(this.currentFrame == 98)
            {
               if(setHitTest(this,this.boxHit,4,1,"stun",1.2,4,0.5))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.crushEffect(clip.x - 70,clip.y - 25,1.5,-1);
                  }
                  else
                  {
                     mGF.effectMgr.crushEffect(clip.x + 70,clip.y - 25,1.5,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_strike",0.6);
               }
            }
            if(this.currentFrame == 89)
            {
               mGF.soundMgr.playSoundEffect("se_swing2",0.6);
            }
            if(this.currentFrame == 96)
            {
               mGF.soundMgr.playSoundEffect("hit_ground4",0.3);
            }
            if(this.currentFrame >= 89 && this.currentFrame <= 98)
            {
               setDashMove(4);
            }
            update();
         }
         if(isEnableDestroy())
         {
            this.destroy();
         }
      }
   }
}

