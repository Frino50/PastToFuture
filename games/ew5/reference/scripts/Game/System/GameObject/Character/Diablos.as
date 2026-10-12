package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Diablos extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Diablos()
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
            if(this.currentFrame == 169)
            {
               if(setHitTest(this,this.boxHit,8,0.8,"stun",1.2,3,0.6))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.strikeEffect(clip.x - 50,clip.y - 40,2,-1);
                  }
                  else
                  {
                     mGF.effectMgr.strikeEffect(clip.x + 50,clip.y - 40,2,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_strike4",0.7);
               }
               mGF.soundMgr.playSoundEffect("hit_ground5",1);
            }
            if(this.currentFrame == 213)
            {
               if(setHitTest(this,this.boxHit,5,0.7,"stun",1.2,3,0.6))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.strikeEffect(clip.x - 150,clip.y - 50,3,-1);
                  }
                  else
                  {
                     mGF.effectMgr.strikeEffect(clip.x + 150,clip.y - 50,3,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_strike4",0.6);
               }
               mGF.soundMgr.playSoundEffect("hit_ground5",1);
            }
            if(this.currentFrame == 166)
            {
               mGF.soundMgr.playSoundEffect("se_swing7",0.6);
            }
            if(this.currentFrame == 210)
            {
               mGF.soundMgr.playSoundEffect("se_swing7",0.7);
            }
            if(this.currentFrame >= 56 && this.currentFrame <= 65)
            {
               setSpeed(2);
            }
            else if(this.currentFrame >= 102 && this.currentFrame <= 115)
            {
               setSpeed(2);
            }
            else if(this.currentFrame >= 142 && this.currentFrame <= 156)
            {
               setSpeed(2);
            }
            else
            {
               setSpeed(0);
            }
            if(this.currentFrame == 63)
            {
               mGF.soundMgr.playSoundEffect("hit_ground5",0.3);
            }
            if(this.currentFrame == 113)
            {
               mGF.soundMgr.playSoundEffect("hit_ground5",0.3);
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

